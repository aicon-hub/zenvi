//! Model downloads, kept out of the interface.
//!
//! The interface asks for a download and reads progress; everything else, which
//! is the worker thread, the checksum check and the messages between them, lives
//! here in plain Rust. No drawing code, so a different interface can run the same
//! downloads without copying this.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

use crate::models;

/// What the worker reports back.
pub enum Event {
    /// Bytes done and the total, for the row's progress bar.
    Progress { done: u64, total: u64 },
    /// The file is on disk and verified, at this path.
    Finished(PathBuf),
    /// It failed, and this is the reason to show.
    Failed(String),
}

/// Bytes of half-finished downloads found for one model, and how many files
/// they were. A download that is killed rather than failing leaves its `.part`
/// file behind, because nothing gets to run on the way out.
pub fn stale_parts(dir: &Path, entry: &'static models::ModelEntry) -> (u64, usize) {
    let mut bytes = 0;
    let mut count = 0;
    for part in entry.parts {
        let path = zenvi_core::download::part_path(&dir.join(part.filename));
        if let Ok(meta) = std::fs::metadata(&path) {
            bytes += meta.len();
            count += 1;
        }
    }
    (bytes, count)
}

/// Removes those half-finished files, returning the bytes reclaimed.
///
/// Only the parts of the model about to be fetched are touched: another model's
/// download, or a finished file, is not this function's business.
pub fn clear_stale_parts(dir: &Path, entry: &'static models::ModelEntry) -> std::io::Result<u64> {
    let mut freed = 0;
    for part in entry.parts {
        let path = zenvi_core::download::part_path(&dir.join(part.filename));
        // Measured before it is removed: afterwards there is nothing to measure,
        // which is how the first version of this function reported freeing zero
        // bytes while deleting a file.
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        match std::fs::remove_file(&path) {
            Ok(()) => freed += size,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(freed)
}

/// The download in flight, if any.
#[derive(Default)]
pub struct Downloads {
    rx: Option<Receiver<Event>>,
    /// The model being fetched, so only its row shows progress.
    id: String,
    done: u64,
    total: u64,
    /// Bytes of stale partial files removed before this download started, so
    /// the interface can say what it cleaned up.
    reclaimed: u64,
}

impl Downloads {
    pub fn new() -> Self {
        Self::default()
    }

    /// The model being fetched, if one is.
    pub fn id(&self) -> Option<&str> {
        self.rx.as_ref().map(|_| self.id.as_str())
    }

    /// Done and total bytes, for the row that is running.
    pub fn progress(&self) -> (u64, u64) {
        (self.done, self.total)
    }

    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    /// Bytes of half-finished files this download cleaned up, read once.
    pub fn take_reclaimed(&mut self) -> u64 {
        std::mem::take(&mut self.reclaimed)
    }

    /// Starts a download on a worker thread. The catalogue's pinned checksum is
    /// what decides whether the file is kept, and it is checked in the core's
    /// download function, not here.
    ///
    /// The caller gets progress by polling [`Self::poll`]. Nothing here asks the
    /// interface to repaint, because nothing here knows an interface exists.
    pub fn start(&mut self, dir: &Path, entry: &'static models::ModelEntry) -> Result<(), String> {
        if self.running() {
            return Err("a download is already running".to_string());
        }
        let dir = dir.to_path_buf();
        // A previous attempt that was killed rather than failing leaves a
        // `.part` file behind. Clear it now, and remember how much that freed.
        self.reclaimed = match clear_stale_parts(&dir, entry) {
            Ok(bytes) => bytes,
            Err(e) => {
                return Err(format!("could not clear a half-finished download: {e}"));
            }
        };
        let total: u64 = entry.total_bytes();
        self.id = entry.id.to_string();
        self.done = 0;
        self.total = total;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            for part in entry.parts {
                let dest = dir.join(part.filename);
                if dest.exists() {
                    continue;
                }
                let url = entry.part_url(part);
                let sent = tx.clone();
                let result = zenvi_core::net::download_file(
                    &url,
                    &dest,
                    part.size_bytes,
                    part.sha256,
                    |done| {
                        let _ = sent.send(Event::Progress { done, total });
                    },
                );
                if let Err(e) = result {
                    // The failure carries what to do about it, so the screen does
                    // not have to interpret an error message.
                    let _ = tx.send(Event::Failed(format!("{e} {}", e.advice())));
                    return;
                }
            }
            let _ = tx.send(Event::Finished(dir.join(entry.local_name())));
        });
        Ok(())
    }

    /// Takes everything the worker has said since the last call, without
    /// blocking. The interface calls this once a frame.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let mut finished = false;
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                match &ev {
                    Event::Progress { done, total } => {
                        self.done = *done;
                        self.total = *total;
                    }
                    Event::Finished(_) | Event::Failed(_) => {
                        self.done = 0;
                        self.total = 0;
                        finished = true;
                    }
                }
                out.push(ev);
            }
        }
        if finished {
            self.rx = None;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_download_stops_running_and_reports_once() {
        // Driven without a thread, so the state machine is tested rather than
        // the network.
        let (tx, rx) = channel();
        let mut d = Downloads { rx: Some(rx), id: "qwen05".to_string(), done: 10, total: 100, reclaimed: 0 };
        assert!(d.running());
        assert_eq!(d.id(), Some("qwen05"));
        assert_eq!(d.progress(), (10, 100));
        tx.send(Event::Progress { done: 50, total: 100 }).unwrap();
        let events = d.poll();
        assert_eq!(events.len(), 1);
        assert_eq!(d.progress(), (50, 100), "progress is kept for the frame that shows it");
        tx.send(Event::Finished(PathBuf::from("/models/qwen05.gguf"))).unwrap();
        let events = d.poll();
        assert_eq!(events.len(), 1);
        assert_eq!(d.progress(), (0, 0), "a finished download leaves no progress bar behind");
        assert!(!d.running(), "a finished download is no longer running");
        assert_eq!(d.id(), None);
        assert!(d.poll().is_empty(), "nothing is reported twice");
    }

    #[test]
    fn a_half_finished_download_is_cleared_before_the_next_one_starts() {
        let dir = std::env::temp_dir().join("zenvi-stale-parts");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let entry = &models::CATALOGUE[0];
        let part = entry.parts[0];
        let stale = zenvi_core::download::part_path(&dir.join(part.filename));
        std::fs::write(&stale, vec![0u8; 1234]).unwrap();
        // A finished file, and another model's half-done file, both stay.
        let finished = dir.join(part.filename);
        std::fs::write(&finished, b"done").unwrap();
        let other = &models::CATALOGUE[1];
        let other_part = zenvi_core::download::part_path(&dir.join(other.parts[0].filename));
        std::fs::write(&other_part, b"other").unwrap();

        let (bytes, count) = stale_parts(&dir, entry);
        assert_eq!((bytes, count), (1234, 1), "one stale part for this model");
        let freed = clear_stale_parts(&dir, entry).unwrap();
        assert_eq!(freed, 1234);
        assert!(!stale.exists(), "the half-finished file is gone");
        assert!(finished.exists(), "a finished file is not touched");
        assert!(other_part.exists(), "another model's download is not touched");
        assert_eq!(stale_parts(&dir, entry), (0, 0));
    }

    #[test]
    fn a_second_start_is_refused_while_one_runs() {
        let (_tx, rx) = channel();
        let mut d = Downloads { rx: Some(rx), id: "a".to_string(), done: 0, total: 1, reclaimed: 0 };
        let entry = &models::CATALOGUE[0];
        assert!(d.start(Path::new("/tmp"), entry).is_err());
    }
}
