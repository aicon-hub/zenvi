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
    pub host: &'static str,
    pub purpose: &'static str,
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

/// The log is capped so a long-running install cannot fill the disk.
pub const MAX_ENTRIES: usize = 20_000;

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
mod tests {
    use super::*;

    fn entry(route: Route) -> RequestEntry {
        RequestEntry {
            at_ms: 1_700_000_000_000,
            direction: Direction::Out,
            host: "api.example.com",
            purpose: "chat",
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
