//! Export: everything the app stores, as plain JSON, written where a person can
//! reach it.
//!
//! This is deliberately the opposite of the sealed files: it is readable, it is
//! not encrypted, and the screen that offers it says so. An export that was
//! encrypted with the same key file as the data would be no export at all.

use std::path::{Path, PathBuf};

use zenvi_core::items::{MemoryItem, Task, TaskState};

/// The whole store as JSON. Hand-written rather than through a serialiser,
/// because this is the only place the app writes JSON and a dependency for one
/// document is not worth it; the escaping is the part that matters, so it is
/// tested directly.
pub fn to_json(
    memories: &[MemoryItem],
    tasks: &[Task],
    constants: &[(&str, Option<f64>)],
    exported_ms: i64,
) -> String {
    let mut out = String::from("{\n");
    out.push_str(&format!("  \"exported_ms\": {exported_ms},\n"));
    out.push_str("  \"memory\": [\n");
    for (index, item) in memories.iter().enumerate() {
        out.push_str(&format!(
            "    {{\"id\": {}, \"created_ms\": {}, \"edited_ms\": {}, \"text\": {}}}{}\n",
            item.id,
            item.created_ms,
            item.edited_ms,
            quote(&item.text),
            if index + 1 == memories.len() { "" } else { "," }
        ));
    }
    out.push_str("  ],\n  \"tasks\": [\n");
    for (index, task) in tasks.iter().enumerate() {
        let state = match task.state {
            TaskState::Open => "open",
            TaskState::Done => "done",
        };
        out.push_str(&format!(
            "    {{\"id\": {}, \"state\": \"{}\", \"title\": {}}}{}\n",
            task.id,
            state,
            quote(&task.title),
            if index + 1 == tasks.len() { "" } else { "," }
        ));
    }
    out.push_str("  ],\n  \"ledger_figures\": {\n");
    let set: Vec<&(&str, Option<f64>)> = constants.iter().filter(|(_, v)| v.is_some()).collect();
    for (index, (name, value)) in set.iter().enumerate() {
        out.push_str(&format!(
            "    \"{}\": {}{}\n",
            name,
            value.unwrap_or(0.0),
            if index + 1 == set.len() { "" } else { "," }
        ));
    }
    out.push_str("  }\n}\n");
    out
}

/// A JSON string, quoted and escaped. Control characters go out as `\u00XX`,
/// because a memory may contain anything a person can type.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Writes the export beside the data, named by the moment it was made, and
/// returns the path so the screen can show where it went.
pub fn write(dir: &Path, json: &str, exported_ms: i64) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("no folder to export into: {e}"))?;
    let path = dir.join(format!("zenvi-export-{exported_ms}.json"));
    std::fs::write(&path, json).map_err(|e| format!("the export could not be written: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory(id: i64, text: &str) -> MemoryItem {
        MemoryItem { id, text: text.to_string(), created_ms: 1, edited_ms: 2 }
    }

    fn task(id: i64, title: &str, state: TaskState) -> Task {
        Task { id, title: title.to_string(), due_ms: None, reminder_ms: None, state }
    }

    #[test]
    fn the_export_contains_what_was_stored() {
        let json = to_json(
            &[memory(1, "He reads Malayalam first.")],
            &[task(1, "Ring the bank", TaskState::Done)],
            &[("tariff", Some(8.0)), ("pue", None)],
            1234,
        );
        assert!(json.contains("\"text\": \"He reads Malayalam first.\""));
        assert!(json.contains("\"state\": \"done\""));
        assert!(json.contains("\"tariff\": 8"));
        assert!(!json.contains("\"pue\""), "an unset figure should not be exported as a value");
        assert!(json.starts_with('{') && json.trim_end().ends_with('}'));
    }

    #[test]
    fn a_quote_or_a_backslash_cannot_break_the_document() {
        let json = to_json(&[memory(1, "he said \"hello\" and \\ then\nstopped")], &[], &[], 0);
        assert!(json.contains("he said \\\"hello\\\" and \\\\ then\\nstopped"));
        // Every structural quote is still a structural quote: the only unescaped
        // quotes are the ones around the three keys and the value.
        let unescaped = json.matches("\"").count() - json.matches("\\\"").count();
        assert_eq!(unescaped % 2, 0, "the quotes are unbalanced, so the document is broken");
    }

    #[test]
    fn the_file_is_written_where_it_says() {
        let dir = std::env::temp_dir().join("zenvi-export-test");
        let _ = std::fs::remove_dir_all(&dir);
        let json = to_json(&[memory(1, "kept")], &[], &[], 99);
        let path = write(&dir, &json, 99).unwrap();
        assert!(path.ends_with("zenvi-export-99.json"));
        let back = std::fs::read_to_string(&path).unwrap();
        assert_eq!(back, json);
        // And it is readable, which is the point of an export.
        assert!(back.contains("kept"));
    }
}
