//! Tasks: one line per task in one sealed file.
//!
//! A task is a title and whether it is done. Due dates and reminders exist in
//! `zenvi_core::items` and are not on the screen yet, so they are not in the
//! file either: storing a field nothing can set or show would be a claim the
//! interface cannot keep.

use std::path::{Path, PathBuf};

use zenvi_core::items::{self, Task, TaskState};

use crate::sealed::{escape, unescape, SealedFile};

const DATA_FILE: &str = "tasks.bin";

pub struct Tasks {
    items: Vec<Task>,
    file: SealedFile,
}

impl Tasks {
    pub fn open(dir: &Path) -> Result<Tasks, String> {
        let file = SealedFile::open(dir, DATA_FILE)?;
        let items = parse(&file.read_lines()?);
        Ok(Tasks { items, file })
    }

    pub fn items(&self) -> &[Task] {
        &self.items
    }

    pub fn open_count(&self) -> usize {
        self.items.iter().filter(|t| t.state == TaskState::Open).count()
    }

    pub fn add(&mut self, title: &str) -> Result<(), String> {
        let title = items::validate_title(title).map_err(|e| match e {
            items::Invalid::Empty => "Nothing to add: the title is empty.".to_string(),
            items::Invalid::TooLong { max } => format!("That is longer than {max} characters."),
            items::Invalid::ReminderAfterDue => "The reminder is after the due date.".to_string(),
        })?;
        let id = self.items.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.items.push(Task { id, title, due_ms: None, reminder_ms: None, state: TaskState::Open });
        self.save()
    }

    /// Marks a task done, or puts it back. Returns whether it found the task.
    pub fn set_done(&mut self, id: i64, done: bool) -> Result<(), String> {
        let state = if done { TaskState::Done } else { TaskState::Open };
        let mut found = false;
        for task in self.items.iter_mut() {
            if task.id == id {
                task.state = state;
                found = true;
            }
        }
        if found {
            self.save()?;
        }
        Ok(())
    }

    pub fn delete(&mut self, id: i64) -> Result<(), String> {
        let before = self.items.len();
        self.items.retain(|t| t.id != id);
        if self.items.len() == before {
            return Ok(());
        }
        self.save()
    }

    /// Removes every task and writes the empty file.
    pub fn clear(&mut self) -> Result<(), String> {
        self.items.clear();
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let lines: Vec<String> = self
            .items
            .iter()
            .map(|t| {
                let state = match t.state {
                    TaskState::Open => "open",
                    TaskState::Done => "done",
                };
                format!("{}\t{}\t{}", t.id, state, escape(&t.title))
            })
            .collect();
        self.file.write_lines(&lines)
    }
}

fn parse(lines: &[String]) -> Vec<Task> {
    let mut items = Vec::new();
    for line in lines {
        let mut parts = line.splitn(3, '\t');
        let (Some(id), Some(state), Some(title)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let Ok(id) = id.parse::<i64>() else { continue };
        items.push(Task {
            id,
            title: unescape(title),
            due_ms: None,
            reminder_ms: None,
            state: if state == "done" { TaskState::Done } else { TaskState::Open },
        });
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-tasks-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_task_survives_a_reopen() {
        let d = dir("reopen");
        {
            let mut tasks = Tasks::open(&d).unwrap();
            tasks.add("Ring the bank").unwrap();
            tasks.add("Read the letter").unwrap();
        }
        let tasks = Tasks::open(&d).unwrap();
        assert_eq!(tasks.items().len(), 2);
        assert_eq!(tasks.open_count(), 2);
        assert_eq!(tasks.items()[0].title, "Ring the bank");
    }

    #[test]
    fn a_task_marked_done_stays_done() {
        let d = dir("done");
        let mut tasks = Tasks::open(&d).unwrap();
        tasks.add("Ring the bank").unwrap();
        tasks.set_done(1, true).unwrap();
        assert_eq!(Tasks::open(&d).unwrap().open_count(), 0);
        tasks.set_done(1, false).unwrap();
        assert_eq!(Tasks::open(&d).unwrap().open_count(), 1);
    }

    #[test]
    fn a_deleted_task_is_gone_and_an_empty_title_is_refused() {
        let d = dir("delete");
        let mut tasks = Tasks::open(&d).unwrap();
        assert!(tasks.add("  ").is_err());
        tasks.add("one").unwrap();
        tasks.add("two").unwrap();
        tasks.delete(1).unwrap();
        let reopened = Tasks::open(&d).unwrap();
        assert_eq!(reopened.items().len(), 1);
        assert_eq!(reopened.items()[0].title, "two");
    }

    #[test]
    fn clearing_leaves_nothing_behind() {
        let d = dir("clear");
        let mut tasks = Tasks::open(&d).unwrap();
        tasks.add("one").unwrap();
        tasks.add("two").unwrap();
        tasks.clear().unwrap();
        assert!(Tasks::open(&d).unwrap().items().is_empty());
    }

    #[test]
    fn the_file_on_disk_does_not_contain_the_words() {
        let d = dir("sealed");
        let mut tasks = Tasks::open(&d).unwrap();
        tasks.add("a secret errand").unwrap();
        let raw = std::fs::read(d.join(DATA_FILE)).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("secret"));
    }
}
