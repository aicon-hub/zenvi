//! Memory: what the assistant is allowed to recall, kept in one encrypted file.
//!
//! The key is 32 random bytes in a file beside the data, created on first use
//! and readable only by this app. On Android the app's private directory is
//! protected by the operating system's sandbox and the manifest sets
//! `allowBackup="false"`, so another app cannot read the key and it is not swept
//! into a cloud backup.
//!
//! What that does not cover, stated plainly: a rooted device, or anyone who
//! extracts the app's data, can read the key and therefore the file. The Android
//! Keystore is where this key belongs, and `crates/zenvi-core/src/store.rs` was
//! written expecting the platform to supply it from there. That is not wired
//! yet; this file is the fallback, and AUDIT.md records it as a limit rather
//! than as done.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use zenvi_core::items::{self, MemoryItem};
use zenvi_core::store;

const KEY_FILE: &str = "memory.key";
const DATA_FILE: &str = "memory.bin";

/// The stored memories, and where they live.
pub struct Memory {
    items: Vec<MemoryItem>,
    path: PathBuf,
    key: [u8; 32],
}

impl Memory {
    /// Opens the memory in a directory, creating the key on first use. A file
    /// that cannot be opened is reported rather than replaced: losing what
    /// somebody saved because the key went missing would be worse than saying
    /// so.
    pub fn open(dir: &Path) -> Result<Memory, String> {
        fs::create_dir_all(dir).map_err(|e| format!("no folder for memory: {e}"))?;
        let key = load_or_create_key(&dir.join(KEY_FILE))?;
        let path = dir.join(DATA_FILE);
        let items = match store::read(&path) {
            Ok(blob) => {
                let plain = store::open(&key, &blob)?;
                parse(&String::from_utf8_lossy(&plain))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("memory could not be read: {e}")),
        };
        Ok(Memory { items, path, key })
    }

    pub fn items(&self) -> &[MemoryItem] {
        &self.items
    }

    /// Adds a memory and writes the file. The text is validated by the core, so
    /// the same rule holds on every platform.
    pub fn add(&mut self, text: &str, now_ms: i64) -> Result<(), String> {
        let text = items::validate_memory_text(text).map_err(|e| match e {
            items::Invalid::Empty => "Nothing to save: the line is empty.".to_string(),
            items::Invalid::TooLong { max } => format!("That is longer than {max} characters."),
            items::Invalid::ReminderAfterDue => "The reminder is after the due date.".to_string(),
        })?;
        let id = self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
        self.items.push(MemoryItem { id, text, created_ms: now_ms, edited_ms: now_ms });
        self.save()
    }

    /// Removes one memory by id and writes the file.
    pub fn delete(&mut self, id: i64) -> Result<(), String> {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        if self.items.len() == before {
            return Ok(());
        }
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let blob = store::seal(&self.key, format_items(&self.items).as_bytes())?;
        store::write_atomic(&self.path, &blob).map_err(|e| format!("memory could not be saved: {e}"))
    }
}

/// The key, or a new one written with the tightest permissions this platform
/// offers. A short file is refused rather than padded: a half-written key would
/// silently make the old data unreadable.
fn load_or_create_key(path: &Path) -> Result<[u8; 32], String> {
    match fs::read(path) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            Ok(key)
        }
        Ok(_) => Err("the memory key is the wrong length, so the memory cannot be opened".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let key: [u8; 32] = store::random_key();
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options
                .open(path)
                .map_err(|e| format!("the memory key could not be created: {e}"))?;
            file.write_all(&key)
                .map_err(|e| format!("the memory key could not be written: {e}"))?;
            file.sync_all()
                .map_err(|e| format!("the memory key could not be flushed: {e}"))?;
            Ok(key)
        }
        Err(e) => Err(format!("the memory key could not be read: {e}")),
    }
}

/// One record per line: id, created, edited, then the text with its backslashes
/// and newlines escaped, so a memory with a line break in it is one record.
fn format_items(items: &[MemoryItem]) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            item.id,
            item.created_ms,
            item.edited_ms,
            escape(&item.text)
        ));
    }
    out
}

fn parse(text: &str) -> Vec<MemoryItem> {
    let mut items = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(4, '\t');
        let (Some(id), Some(created), Some(edited), Some(body)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let (Ok(id), Ok(created_ms), Ok(edited_ms)) =
            (id.parse::<i64>(), created.parse::<i64>(), edited.parse::<i64>())
        else {
            continue;
        };
        items.push(MemoryItem { id, text: unescape(body), created_ms, edited_ms });
    }
    items
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r")
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-memory-{name}"));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_memory_survives_a_reopen() {
        let d = dir("reopen");
        {
            let mut memory = Memory::open(&d).unwrap();
            memory.add("He reads Malayalam first.", 1000).unwrap();
            memory.add("The phone is a Pixel.", 2000).unwrap();
        }
        let memory = Memory::open(&d).unwrap();
        assert_eq!(memory.items().len(), 2);
        assert_eq!(memory.items()[0].text, "He reads Malayalam first.");
        assert_eq!(memory.items()[1].id, 2);
    }

    #[test]
    fn a_memory_can_be_deleted() {
        let d = dir("delete");
        let mut memory = Memory::open(&d).unwrap();
        memory.add("first", 1).unwrap();
        memory.add("second", 2).unwrap();
        memory.delete(1).unwrap();
        let reopened = Memory::open(&d).unwrap();
        assert_eq!(reopened.items().len(), 1);
        assert_eq!(reopened.items()[0].text, "second");
    }

    #[test]
    fn an_empty_line_is_refused_and_nothing_is_written() {
        let d = dir("empty");
        let mut memory = Memory::open(&d).unwrap();
        assert!(memory.add("   ", 1).is_err());
        assert!(memory.items().is_empty());
        assert_eq!(Memory::open(&d).unwrap().items().len(), 0);
    }

    #[test]
    fn a_line_break_in_a_memory_does_not_become_a_second_record() {
        let d = dir("newline");
        let mut memory = Memory::open(&d).unwrap();
        memory.add("first line\nsecond line", 1).unwrap();
        let reopened = Memory::open(&d).unwrap();
        assert_eq!(reopened.items().len(), 1);
        assert_eq!(reopened.items()[0].text, "first line\nsecond line");
    }

    #[test]
    fn the_file_on_disk_does_not_contain_the_words() {
        // The point of sealing it: a copied file is not readable without the key.
        let d = dir("sealed");
        let mut memory = Memory::open(&d).unwrap();
        memory.add("a secret the file must not show", 1).unwrap();
        let raw = fs::read(d.join(DATA_FILE)).unwrap();
        let text = String::from_utf8_lossy(&raw);
        assert!(!text.contains("secret"), "the memory file is not encrypted");
    }

    #[test]
    fn a_different_key_cannot_open_the_file() {
        let d = dir("wrongkey");
        {
            let mut memory = Memory::open(&d).unwrap();
            memory.add("kept", 1).unwrap();
        }
        // A different 32 bytes in the key file: the data must not open.
        fs::write(d.join(KEY_FILE), [7u8; 32]).unwrap();
        assert!(Memory::open(&d).is_err());
    }
}
