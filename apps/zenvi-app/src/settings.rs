//! The settings file, and nothing else.
//!
//! This is the first piece of the app's logic to sit outside the interface: the
//! values are read and written here, in plain Rust with no drawing in sight, so
//! a different interface can use the same settings without copying them. The
//! file is one `key=value` per line, and writing one value leaves the others
//! exactly as they were.

use std::path::Path;

use crate::Theme;

/// Reads the one saved setting this build has. A missing or unreadable file is
/// the default, not an error: the app must open on a fresh install.
pub(crate) fn read_engine_setting(path: &Path) -> Option<bool> {
    let text = std::fs::read_to_string(path).ok()?;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("engine_enabled=") {
            return Some(value.trim() == "1");
        }
    }
    None
}

/// Reads one value from the settings file. Every setting lives on its own line
/// as `key=value`, so writing one never has to know about the others.
pub(crate) fn read_setting(path: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let prefix = format!("{key}=");
    text.lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .map(|v| v.trim().to_string())
}

/// Writes one value and keeps every other line exactly as it was. The old
/// writers rebuilt the file from the one setting they knew, which lost the
/// others as soon as there were two.
pub(crate) fn update_setting(path: &Path, key: &str, value: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let existing = std::fs::read_to_string(path).unwrap_or_default();
    let prefix = format!("{key}=");
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|l| !l.starts_with(prefix.as_str()))
        .map(|l| l.to_string())
        .collect();
    lines.push(format!("{key}={value}"));
    let mut text = lines.join("\n");
    text.push('\n');
    std::fs::write(path, text)
}

/// Reads the saved theme, or Amber when nothing is saved or the line is not one
/// of ours.
pub(crate) fn read_theme_setting(path: &Path) -> Option<Theme> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .find_map(|l| l.strip_prefix("theme="))
        .and_then(Theme::from_key)
}

/// Writes the theme beside the engine switch, keeping the other line.
pub(crate) fn write_theme_setting(path: &Path, theme: Theme) -> std::io::Result<()> {
    update_setting(path, "theme", theme.key())
}

/// Writes it back. A failure is logged by the caller and the app keeps working
/// for this session, which is better than refusing the change.
pub(crate) fn write_engine_setting(path: &Path, on: bool) -> std::io::Result<()> {
    update_setting(path, "engine_enabled", if on { "1" } else { "0" })
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-settings-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("settings.txt")
    }

    #[test]
    fn a_saved_switch_is_read_back() {
        let path = temp("switch");
        write_engine_setting(&path, true).unwrap();
        assert_eq!(read_engine_setting(&path), Some(true));
        write_engine_setting(&path, false).unwrap();
        assert_eq!(read_engine_setting(&path), Some(false));
    }

    #[test]
    fn a_missing_file_means_the_default_and_not_an_error() {
        let path = std::env::temp_dir().join("zenvi-settings-absent/settings.txt");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert_eq!(read_engine_setting(&path), None);
        assert_eq!(read_theme_setting(&path), None);
        assert_eq!(read_setting(&path, "text"), None);
    }

    #[test]
    fn a_file_without_the_setting_means_the_default() {
        let path = temp("other");
        std::fs::write(&path, "something_else=1\n").unwrap();
        assert_eq!(read_engine_setting(&path), None);
    }

    #[test]
    fn writing_one_setting_keeps_the_others() {
        let path = temp("keep");
        write_engine_setting(&path, true).unwrap();
        write_theme_setting(&path, Theme::Jade).unwrap();
        update_setting(&path, "text", "large").unwrap();
        assert_eq!(read_engine_setting(&path), Some(true));
        assert_eq!(read_theme_setting(&path), Some(Theme::Jade));
        assert_eq!(read_setting(&path, "text").as_deref(), Some("large"));
        write_engine_setting(&path, false).unwrap();
        assert_eq!(read_theme_setting(&path), Some(Theme::Jade));
        assert_eq!(read_setting(&path, "text").as_deref(), Some("large"));
    }

    #[test]
    fn a_setting_is_replaced_rather_than_repeated() {
        let path = temp("replace");
        update_setting(&path, "text", "large").unwrap();
        update_setting(&path, "text", "small").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("text=").count(), 1);
        assert_eq!(read_setting(&path, "text").as_deref(), Some("small"));
    }
}
