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

/// The download in flight, if any.
#[derive(Default)]
pub struct Downloads {
    rx: Option<Receiver<Event>>,
    /// The model being fetched, so only its row shows progress.
    id: String,
    done: u64,
    total: u64,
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
                    let _ = tx.send(Event::Failed(e.to_string()));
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
        let mut d = Downloads { rx: Some(rx), id: "qwen05".to_string(), done: 10, total: 100 };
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
    fn a_second_start_is_refused_while_one_runs() {
        let (_tx, rx) = channel();
        let mut d = Downloads { rx: Some(rx), id: "a".to_string(), done: 0, total: 1 };
        let entry = &models::CATALOGUE[0];
        assert!(d.start(Path::new("/tmp"), entry).is_err());
    }
}
