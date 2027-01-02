//! Memory: what the assistant is allowed to recall.
//!
//! One line per memory in one sealed file. The key, the sealing and the write
//! that leaves either the old file or the new one are in `sealed.rs`, which
//! tasks use too.

use std::path::{Path, PathBuf};

use zenvi_core::items::{self, MemoryItem};

use crate::sealed::{escape, unescape, SealedFile};

const DATA_FILE: &str = "memory.bin";

/// The stored memories, and the file they live in.
pub struct Memory {
    items: Vec<MemoryItem>,
    file: SealedFile,
}

impl Memory {
    pub fn open(dir: &Path) -> Result<Memory, String> {
        let file = SealedFile::open(dir, DATA_FILE)?;
        let items = parse(&file.read_lines()?);
        Ok(Memory { items, file })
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

    /// Removes every memory and writes the empty file. The file stays, so the
    /// next start does not have to recreate it.
    pub fn clear(&mut self) -> Result<(), String> {
        self.items.clear();
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let lines: Vec<String> = self
            .items
            .iter()
            .map(|item| {
                format!(
                    "{}\t{}\t{}\t{}",
                    item.id,
                    item.created_ms,
                    item.edited_ms,
                    escape(&item.text)
                )
            })
            .collect();
        self.file.write_lines(&lines)
    }
}

fn parse(lines: &[String]) -> Vec<MemoryItem> {
    let mut items = Vec::new();
    for line in lines {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-memory-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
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
    fn clearing_leaves_nothing_behind() {
        let d = dir("clear");
        let mut memory = Memory::open(&d).unwrap();
        memory.add("first", 1).unwrap();
        memory.add("second", 2).unwrap();
        memory.clear().unwrap();
        assert!(Memory::open(&d).unwrap().items().is_empty());
    }

    #[test]
    fn the_file_on_disk_does_not_contain_the_words() {
        // The point of sealing it: a copied file is not readable without the key.
        let d = dir("sealed");
        let mut memory = Memory::open(&d).unwrap();
        memory.add("a secret the file must not show", 1).unwrap();
        let raw = std::fs::read(d.join(DATA_FILE)).unwrap();
        let text = String::from_utf8_lossy(&raw);
        assert!(!text.contains("secret"), "the memory file is not encrypted");
    }
}
