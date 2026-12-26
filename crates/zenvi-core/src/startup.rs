//! Startup markers: a line on disk before each step, flushed before the step
//! runs, so a process that dies leaves behind the name of the step that killed
//! it.
//!
//! The file lives in the app's own data directory, which survives reinstalling a
//! different build of the same package. That is what lets a build without the
//! engine read what a build with the engine wrote before it died.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// How many lines the file keeps. A startup file only needs the recent past.
pub const MAX_LINES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at_ms: i64,
    pub build: String,
    pub step: String,
}

impl Mark {
    pub fn to_line(&self) -> String {
        format!("{}\t{}\t{}", self.at_ms, self.build, self.step)
    }

    pub fn parse_line(line: &str) -> Option<Mark> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 3 {
            return None;
        }
        Some(Mark {
            at_ms: parts[0].parse().ok()?,
            build: parts[1].to_string(),
            step: parts[2].to_string(),
        })
    }
}

pub struct Marks {
    path: PathBuf,
}

impl Marks {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes one marker and flushes it to the disk before returning. The
    /// caller marks before the step it is about to take, never after.
    pub fn mark(&self, build: &str, step: &str) {
        let at_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let line = Mark { at_ms, build: build.to_string(), step: step.to_string() }.to_line();
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = file.write_all(format!("{line}\n").as_bytes());
            // Flush and sync before the caller takes the step, so a process that
            // dies in the step leaves this line on the disk.
            let _ = file.flush();
            let _ = file.sync_all();
        }
        let _ = self.trim();
    }

    /// The last marker written, which is the step the previous run died in when
    /// the previous run did not finish.
    pub fn last(&self) -> Option<Mark> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        text.lines().rev().find_map(Mark::parse_line)
    }

    fn trim(&self) -> std::io::Result<()> {
        let text = std::fs::read_to_string(&self.path)?;
        let count = text.lines().count();
        if count <= MAX_LINES * 2 {
            return Ok(());
        }
        let keep: Vec<&str> = text.lines().skip(count - MAX_LINES).collect();
        std::fs::write(&self.path, keep.join("\n") + "\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-marks-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("startup.txt")
    }

    #[test]
    fn the_last_marker_is_the_step_that_was_running() {
        let path = temp("order");
        let marks = Marks::new(path);
        marks.mark("0.8.0", "process start");
        marks.mark("0.8.0", "window");
        marks.mark("0.8.0", "engine library load begin");
        let last = marks.last().unwrap();
        assert_eq!(last.step, "engine library load begin");
        assert_eq!(last.build, "0.8.0");
        assert!(last.at_ms > 0);
    }

    #[test]
    fn markers_are_on_disk_immediately_not_only_in_memory() {
        let path = temp("flushed");
        let marks = Marks::new(path.clone());
        marks.mark("0.8.0", "engine library load begin");
        // A different reader, as a later build would be.
        let read_back = Marks::new(path).last().unwrap();
        assert_eq!(read_back.step, "engine library load begin");
    }

    #[test]
    fn no_file_means_nothing_to_report() {
        let marks = Marks::new(std::env::temp_dir().join("zenvi-marks-missing/startup.txt"));
        assert_eq!(marks.last(), None);
    }

    #[test]
    fn the_file_is_trimmed_but_keeps_the_newest_lines() {
        let path = temp("trim");
        let marks = Marks::new(path.clone());
        for i in 0..(MAX_LINES * 2 + 10) {
            marks.mark("0.8.0", &format!("step {i}"));
        }
        assert_eq!(marks.last().unwrap().step, format!("step {}", MAX_LINES * 2 + 9));
        let count = std::fs::read_to_string(&path).unwrap().lines().count();
        assert!(count <= MAX_LINES * 2);
    }
}
