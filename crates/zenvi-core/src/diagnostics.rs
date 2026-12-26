//! A local log the user can read and send when something goes wrong.
//!
//! Nothing here leaves the device. The file is written where the platform says
//! the app's own data lives, and the Diagnostics screen shows the tail.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// How many lines the file keeps. Older lines are dropped when it grows past
/// twice this, so the file cannot grow without limit on a phone.
pub const KEEP_LINES: usize = 500;

pub struct Diagnostics {
    path: PathBuf,
}

impl Diagnostics {
    pub fn new(dir: &Path) -> std::io::Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self { path: dir.join("diagnostics.log") })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends one line with a timestamp in seconds since the Unix epoch.
    /// Logging never panics: a failure to write must not take the app down.
    pub fn log(&self, message: &str) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = format!("{stamp} {message}\n");
        let _ = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut f| f.write_all(line.as_bytes()));
        let _ = self.trim();
    }

    fn trim(&self) -> std::io::Result<()> {
        let text = fs::read_to_string(&self.path)?;
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() <= KEEP_LINES * 2 {
            return Ok(());
        }
        let keep = lines[lines.len() - KEEP_LINES..].join("\n") + "\n";
        fs::write(&self.path, keep)
    }

    /// The last `count` lines, for the Diagnostics screen.
    pub fn tail(&self, count: usize) -> String {
        let text = fs::read_to_string(&self.path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let start = lines.len().saturating_sub(count);
        lines[start..].join("\n")
    }

    /// A plain summary the user can paste into a message.
    pub fn summary(&self, platform: &str, version: &str, model: &str) -> String {
        format!(
            "Zenvi {version}\nplatform: {platform}\nmodel: {model}\nlog: {}\n---\n{}",
            self.path.display(),
            self.tail(120)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-diag-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_line_survives_and_can_be_read_back() {
        let dir = temp_dir("basic");
        let d = Diagnostics::new(&dir).unwrap();
        d.log("engine started");
        assert!(d.tail(10).contains("engine started"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_tail_is_limited_to_the_requested_lines() {
        let dir = temp_dir("tail");
        let d = Diagnostics::new(&dir).unwrap();
        for i in 0..50 {
            d.log(&format!("line {i}"));
        }
        let tail = d.tail(5);
        assert_eq!(tail.lines().count(), 5);
        assert!(tail.contains("line 49"));
        assert!(!tail.contains("line 40"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_file_does_not_grow_without_limit() {
        let dir = temp_dir("trim");
        let d = Diagnostics::new(&dir).unwrap();
        for i in 0..(KEEP_LINES * 2 + 100) {
            d.log(&format!("entry {i}"));
        }
        let text = fs::read_to_string(d.path()).unwrap();
        assert!(text.lines().count() <= KEEP_LINES * 2 + 1);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_missing_file_reads_as_empty_rather_than_failing() {
        let dir = temp_dir("empty");
        let d = Diagnostics::new(&dir).unwrap();
        assert_eq!(d.tail(10), "");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_summary_carries_platform_version_and_model() {
        let dir = temp_dir("summary");
        let d = Diagnostics::new(&dir).unwrap();
        d.log("started");
        let s = d.summary("android 15", "0.2.0", "qwen2.5-1.5b");
        assert!(s.contains("android 15"));
        assert!(s.contains("0.2.0"));
        assert!(s.contains("qwen2.5-1.5b"));
        assert!(s.contains("started"));
        fs::remove_dir_all(&dir).ok();
    }
}
