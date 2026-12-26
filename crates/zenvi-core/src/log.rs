//! The request log: every network call the app makes, written where the user
//! can read and export it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Out,
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Local,
    LocalLaptop,
    Cloud,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequestEntry {
    /// Unix milliseconds.
    pub at_ms: i64,
    pub direction: Direction,
    pub host: String,
    pub purpose: String,
    pub route: Route,
    pub model: Option<String>,
    pub bytes: u64,
}

impl RequestEntry {
    /// One line per request, tab separated, for the export file and the screen.
    pub fn to_line(&self) -> String {
        let dir = match self.direction {
            Direction::Out => "out",
            Direction::In => "in",
        };
        let route = match self.route {
            Route::Local => "local",
            Route::LocalLaptop => "local-laptop",
            Route::Cloud => "cloud",
        };
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.at_ms,
            dir,
            self.host,
            self.purpose,
            route,
            self.model.clone().unwrap_or_else(|| "-".to_string()),
            self.bytes
        )
    }
}

/// The in-memory log is capped so a long session cannot grow without bound.
pub const MAX_ENTRIES: usize = 20_000;

/// Where the log lives once the app has told the core. None means nothing has
/// been recorded to disk, which is the case in tests.
static LOG_PATH: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Points the request log at a file. Called once at startup with the app's own
/// data directory.
pub fn set_log_path(path: std::path::PathBuf) {
    let _ = LOG_PATH.set(path);
}

/// The file the log is written to, when one has been set.
pub fn log_path() -> Option<&'static std::path::Path> {
    LOG_PATH.get().map(|p| p.as_path())
}

/// Appends one request to the log on disk. A failure to write is not fatal: the
/// app keeps working and the screen says the log could not be written.
/// How many lines the file keeps. Past this, the oldest lines are dropped when
/// the file is rewritten, so a long-running install cannot fill the disk.
pub const MAX_FILE_LINES: usize = 5_000;

/// Drops the oldest lines when the file has grown past the cap. Called after a
/// write, and a failure here is not worth failing the request over.
fn trim_file(path: &std::path::Path) -> std::io::Result<()> {
    let text = std::fs::read_to_string(path)?;
    let count = text.lines().count();
    if count <= MAX_FILE_LINES * 2 {
        return Ok(());
    }
    let keep: Vec<&str> = text.lines().skip(count - MAX_FILE_LINES).collect();
    std::fs::write(path, keep.join("\n") + "\n")
}

pub fn record(entry: &RequestEntry) -> std::io::Result<()> {
    let Some(path) = LOG_PATH.get() else { return Ok(()) };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(format!("{}\n", entry.to_line()).as_bytes())?;
    drop(file);
    let _ = trim_file(path);
    Ok(())
}

/// Reads the log back, newest last. A line that cannot be parsed is skipped
/// rather than failing the whole file, because a log that breaks the screen is
/// worse than a log with a gap.
pub fn read_from_disk(path: &std::path::Path) -> Vec<RequestEntry> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines().filter_map(RequestEntry::parse_line).collect()
}

impl RequestEntry {
    /// The inverse of `to_line`. None when the line is not one of ours.
    pub fn parse_line(line: &str) -> Option<RequestEntry> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 7 {
            return None;
        }
        let at_ms = parts[0].parse().ok()?;
        let direction = match parts[1] {
            "out" => Direction::Out,
            "in" => Direction::In,
            _ => return None,
        };
        let route = match parts[4] {
            "local" => Route::Local,
            "local-laptop" => Route::LocalLaptop,
            "cloud" => Route::Cloud,
            _ => return None,
        };
        Some(RequestEntry {
            at_ms,
            direction,
            host: parts[2].to_string(),
            purpose: parts[3].to_string(),
            route,
            model: if parts[5] == "-" { None } else { Some(parts[5].to_string()) },
            bytes: parts[6].parse().ok()?,
        })
    }
}

#[derive(Debug, Default)]
pub struct RequestLog {
    entries: Vec<RequestEntry>,
}

impl RequestLog {
    pub fn push(&mut self, entry: RequestEntry) {
        self.entries.push(entry);
        if self.entries.len() > MAX_ENTRIES {
            let drop = self.entries.len() - MAX_ENTRIES;
            self.entries.drain(0..drop);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn cloud_count(&self) -> usize {
        self.entries.iter().filter(|e| e.route == Route::Cloud).count()
    }

    pub fn export(&self) -> String {
        self.entries.iter().map(|e| e.to_line()).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod disk_tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-log-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("requests.log")
    }

    fn entry() -> RequestEntry {
        RequestEntry {
            at_ms: 1_700_000_000_123,
            direction: Direction::Out,
            host: "huggingface.co".to_string(),
            purpose: "model download".to_string(),
            route: Route::Cloud,
            model: None,
            bytes: 491_400_032,
        }
    }

    #[test]
    fn a_line_reads_back_as_the_entry_it_came_from() {
        let line = entry().to_line();
        let back = RequestEntry::parse_line(&line).expect("the line should parse");
        assert_eq!(back, entry());
    }

    #[test]
    fn a_file_round_trips_through_disk() {
        let path = temp("roundtrip");
        std::fs::write(&path, format!("{}\n{}\n", entry().to_line(), entry().to_line())).unwrap();
        let read = read_from_disk(&path);
        assert_eq!(read.len(), 2);
        assert_eq!(read[0], entry());
    }

    #[test]
    fn a_broken_line_is_skipped_and_the_rest_survive() {
        let path = temp("broken");
        std::fs::write(&path, format!("not a line\n{}\n\n", entry().to_line())).unwrap();
        let read = read_from_disk(&path);
        assert_eq!(read.len(), 1);
    }

    #[test]
    fn the_file_is_trimmed_when_it_grows_past_twice_the_cap() {
        let path = temp("trim");
        let line = entry().to_line();
        let many: Vec<String> = std::iter::repeat(line).take(MAX_FILE_LINES * 2 + 5).collect();
        std::fs::write(&path, many.join("\n") + "\n").unwrap();
        trim_file(&path).unwrap();
        assert_eq!(read_from_disk(&path).len(), MAX_FILE_LINES);
    }

    #[test]
    fn a_missing_file_reads_as_no_entries() {
        let path = std::env::temp_dir().join("zenvi-log-does-not-exist/requests.log");
        assert!(read_from_disk(&path).is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(route: Route) -> RequestEntry {
        RequestEntry {
            at_ms: 1_700_000_000_000,
            direction: Direction::Out,
            host: "api.example.com".to_string(),
            purpose: "chat".to_string(),
            route,
            model: Some("qwen2.5-1.5b".into()),
            bytes: 512,
        }
    }

    #[test]
    fn a_cloud_call_is_visible_in_the_line() {
        let line = entry(Route::Cloud).to_line();
        assert!(line.contains("cloud"));
        assert!(line.contains("api.example.com"));
    }

    #[test]
    fn local_calls_are_marked_local() {
        assert!(entry(Route::Local).to_line().contains("\tlocal\t"));
        assert!(entry(Route::LocalLaptop).to_line().contains("local-laptop"));
    }

    #[test]
    fn the_log_is_capped() {
        let mut log = RequestLog::default();
        for _ in 0..(MAX_ENTRIES + 50) {
            log.push(entry(Route::Local));
        }
        assert_eq!(log.len(), MAX_ENTRIES);
    }

    #[test]
    fn cloud_calls_can_be_counted() {
        let mut log = RequestLog::default();
        log.push(entry(Route::Local));
        log.push(entry(Route::Cloud));
        assert_eq!(log.cloud_count(), 1);
    }

    #[test]
    fn a_missing_model_prints_a_dash() {
        let mut e = entry(Route::Local);
        e.model = None;
        assert!(e.to_line().ends_with("\t512"));
        assert!(e.to_line().contains("\t-\t"));
    }
}
