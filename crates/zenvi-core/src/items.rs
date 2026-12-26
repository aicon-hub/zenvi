//! Memory, notes, tasks and reminders.
//!
//! These are plain data with the validation the store enforces, kept here so
//! every platform behaves the same way.

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryItem {
    pub id: i64,
    pub text: String,
    /// Unix milliseconds.
    pub created_ms: i64,
    pub edited_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub updated_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Open,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub due_ms: Option<i64>,
    pub reminder_ms: Option<i64>,
    pub state: TaskState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invalid {
    Empty,
    TooLong { max: usize },
    ReminderAfterDue,
}

/// Memory text is what the assistant is allowed to recall, so it is trimmed and
/// capped rather than silently truncated.
pub fn validate_memory_text(text: &str) -> Result<String, Invalid> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(Invalid::Empty);
    }
    if trimmed.chars().count() > 2000 {
        return Err(Invalid::TooLong { max: 2000 });
    }
    Ok(trimmed.to_string())
}

pub fn validate_title(title: &str) -> Result<String, Invalid> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(Invalid::Empty);
    }
    if trimmed.chars().count() > 200 {
        return Err(Invalid::TooLong { max: 200 });
    }
    Ok(trimmed.to_string())
}

/// A reminder cannot fire after the thing it reminds you about.
pub fn validate_reminder(reminder_ms: Option<i64>, due_ms: Option<i64>) -> Result<(), Invalid> {
    if let (Some(reminder), Some(due)) = (reminder_ms, due_ms) {
        if reminder > due {
            return Err(Invalid::ReminderAfterDue);
        }
    }
    Ok(())
}

/// A task counts as due today when its due date falls inside the local day
/// starting at `day_start_ms`.
pub fn due_on_day(task: &Task, day_start_ms: i64, day_end_ms: i64) -> bool {
    match task.due_ms {
        Some(due) => due >= day_start_ms && due < day_end_ms && task.state == TaskState::Open,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_text_is_trimmed() {
        assert_eq!(validate_memory_text("  likes filter coffee  ").unwrap(), "likes filter coffee");
    }

    #[test]
    fn empty_memory_is_refused() {
        assert_eq!(validate_memory_text("   "), Err(Invalid::Empty));
    }

    #[test]
    fn very_long_memory_is_refused_not_cut() {
        let long = "x".repeat(2001);
        assert_eq!(validate_memory_text(&long), Err(Invalid::TooLong { max: 2000 }));
    }

    #[test]
    fn long_unicode_is_counted_in_characters() {
        // 2000 Malayalam characters is allowed even though it is more bytes.
        let text = "ക".repeat(2000);
        assert!(validate_memory_text(&text).is_ok());
    }

    #[test]
    fn reminder_after_due_is_refused() {
        assert_eq!(validate_reminder(Some(2000), Some(1000)), Err(Invalid::ReminderAfterDue));
        assert!(validate_reminder(Some(500), Some(1000)).is_ok());
        assert!(validate_reminder(None, Some(1000)).is_ok());
    }

    #[test]
    fn only_open_tasks_are_due() {
        let mut t = Task { id: 1, title: "call bank".into(), due_ms: Some(1500), reminder_ms: None, state: TaskState::Open };
        assert!(due_on_day(&t, 1000, 2000));
        t.state = TaskState::Done;
        assert!(!due_on_day(&t, 1000, 2000));
    }

    #[test]
    fn a_task_without_a_date_is_not_due_today() {
        let t = Task { id: 1, title: "someday".into(), due_ms: None, reminder_ms: None, state: TaskState::Open };
        assert!(!due_on_day(&t, 0, 1000));
    }
}
