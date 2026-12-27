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


/// Writes the first-run answers beside the other settings. Each one is its own
/// line, so a half-finished first run is saved as far as it got rather than
/// being lost when the app closes.
pub(crate) fn save_onboarding(path: &Path, o: &zenvi_core::onboarding::Onboarding) -> std::io::Result<()> {
    update_setting(path, "onb_language", &o.language)?;
    update_setting(path, "onb_name", &one_line(&o.name))?;
    update_setting(path, "onb_country", &o.country)?;
    update_setting(path, "onb_currency", &o.currency)?;
    update_setting(path, "onb_mode", o.mode.map(|m| m.key()).unwrap_or(""))?;
    update_setting(path, "onb_model", o.model.as_deref().unwrap_or(""))?;
    Ok(())
}

/// Reads the first-run answers back. Missing lines are unanswered questions,
/// which is what a first run looks like.
pub(crate) fn load_onboarding(path: &Path) -> zenvi_core::onboarding::Onboarding {
    let mode = read_setting(path, "onb_mode").and_then(|v| zenvi_core::onboarding::Mode::from_key(&v));
    zenvi_core::onboarding::Onboarding {
        language: read_setting(path, "onb_language").unwrap_or_default(),
        name: read_setting(path, "onb_name").unwrap_or_default(),
        country: read_setting(path, "onb_country").unwrap_or_default(),
        currency: read_setting(path, "onb_currency").unwrap_or_default(),
        mode,
        model: read_setting(path, "onb_model").filter(|m| !m.is_empty()),
    }
}

/// The settings file is one line per value, so a value with a line break in it
/// would be read back as two settings. A name is the one free-text answer.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ").trim().to_string()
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
    fn the_first_run_answers_round_trip_and_leave_the_other_settings_alone() {
        use zenvi_core::onboarding::{Mode, Onboarding, Step};
        let path = temp("onboarding");
        write_theme_setting(&path, Theme::Rose).unwrap();
        write_engine_setting(&path, true).unwrap();
        let mut o = Onboarding::default();
        o.language = "ml".to_string();
        o.name = "Salman".to_string();
        o.country = "IN".to_string();
        o.currency = "INR".to_string();
        o.mode = Some(Mode::Local);
        o.model = Some("qwen05".to_string());
        save_onboarding(&path, &o).unwrap();
        assert_eq!(load_onboarding(&path), o);
        assert_eq!(read_theme_setting(&path), Some(Theme::Rose), "the theme survives a first run");
        assert_eq!(read_engine_setting(&path), Some(true), "the engine switch survives too");
        // A name typed with a line break does not become a second setting.
        o.name = "Salman\nK".to_string();
        save_onboarding(&path, &o).unwrap();
        let back = load_onboarding(&path);
        assert_eq!(back.name, "Salman K");
        assert_eq!(back.step(), Step::Done);
    }

    #[test]
    fn an_empty_settings_file_is_an_unanswered_first_run() {
        let path = temp("firstrun");
        let o = load_onboarding(&path);
        assert_eq!(o.language, "");
        assert_eq!(o.mode, None);
        assert_eq!(o.step(), zenvi_core::onboarding::Step::Language);
    }

    /// An upgrade is a new build opening a settings file written by an older
    /// one. These tests use synthetic files rather than a device, because the
    /// contract is about what the reader does with an old file, not about the
    /// phone.
    #[test]
    fn a_file_from_before_the_first_run_existed_still_opens() {
        // The 0.9.0 file: one line, the engine switch, nothing else.
        let path = temp("upgrade-090");
        std::fs::write(&path, "engine_enabled=1\n").unwrap();
        assert_eq!(read_engine_setting(&path), Some(true), "the old switch survives");
        assert_eq!(read_theme_setting(&path), None, "the theme did not exist, so it is the default");
        assert_eq!(read_setting(&path, "text"), None);
        let o = load_onboarding(&path);
        assert_eq!(o.language, "", "the first run is unanswered, not broken");
        assert_eq!(o.step(), zenvi_core::onboarding::Step::Language);
    }

    #[test]
    fn a_setting_written_by_a_newer_build_is_kept_not_thrown_away() {
        // Downgrading, or two builds sharing a folder, must not destroy a value
        // the older build does not understand.
        let path = temp("forward");
        std::fs::write(&path, "engine_enabled=0\nfuture_setting=keep-me\n").unwrap();
        write_theme_setting(&path, Theme::Iris).unwrap();
        assert_eq!(read_setting(&path, "future_setting").as_deref(), Some("keep-me"));
        assert_eq!(read_theme_setting(&path), Some(Theme::Iris));
    }

    #[test]
    fn a_file_with_windows_line_endings_and_no_final_newline_reads_correctly() {
        let path = temp("crlf");
        std::fs::write(&path, "engine_enabled=1\r\ntheme=jade\r\ntext=large").unwrap();
        assert_eq!(read_engine_setting(&path), Some(true));
        assert_eq!(read_theme_setting(&path), Some(Theme::Jade));
        assert_eq!(read_setting(&path, "text").as_deref(), Some("large"));
    }

    #[test]
    fn a_repeated_key_from_an_older_build_converges_to_one_line() {
        let path = temp("dupes");
        std::fs::write(&path, "text=large\ntext=small\ntheme=rose\n").unwrap();
        // The first one wins when reading, which is what the older build wrote.
        assert_eq!(read_setting(&path, "text").as_deref(), Some("large"));
        update_setting(&path, "text", "extra").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("text=").count(), 1, "one line after a write");
        assert_eq!(read_setting(&path, "text").as_deref(), Some("extra"));
        assert_eq!(read_theme_setting(&path), Some(Theme::Rose), "the other key is untouched");
    }

    #[test]
    fn a_truncated_file_costs_only_the_line_that_was_cut() {
        // A file cut off mid-write: a partial key at the end, and a good one
        // before it.
        let path = temp("truncated");
        std::fs::write(&path, "engine_enabled=1\ntheme=ja").unwrap();
        assert_eq!(read_engine_setting(&path), Some(true));
        assert_eq!(read_theme_setting(&path), None, "a half-written value is not a value");
        write_theme_setting(&path, Theme::Jade).unwrap();
        assert_eq!(read_theme_setting(&path), Some(Theme::Jade));
        assert_eq!(read_engine_setting(&path), Some(true), "the good line survived the repair");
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
