//! To-do tasks. Who may see or change one is decided in the store, in the same
//! step as the change.

use std::sync::Arc;

use jiff::civil::Date;
use protocol::task::{CreateTask, MAX_TASK_NOTE_CHARS, MAX_TASK_TITLE_CHARS, Task, TasksResponse};

use super::{HouseholdService, Result, ServiceError, TaskEvent};
use crate::TaskChange;

/// Checks a new task and tidies its text: the title is trimmed, and a note that
/// is only white space is no note.
fn check(mut new: CreateTask) -> Result<CreateTask> {
    new.title = new.title.trim().to_owned();
    let title_ok = (1..=MAX_TASK_TITLE_CHARS).contains(&new.title.chars().count())
        && !new.title.chars().any(char::is_control);
    if !title_ok {
        return Err(ServiceError::InvalidName);
    }
    new.note = new
        .note
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty());
    if new
        .note
        .as_ref()
        .is_some_and(|n| n.chars().count() > MAX_TASK_NOTE_CHARS)
    {
        return Err(ServiceError::NoteTooLong);
    }
    if let Some(due) = &new.due {
        // `Date` also reads forms like `+2026-01-02`; only the plain one is a day here.
        let plain = due.len() == 10 && due.bytes().filter(|b| *b == b'-').count() == 2;
        if !plain || due.parse::<Date>().is_err() {
            return Err(ServiceError::InvalidDueDay);
        }
    }
    Ok(new)
}

impl HouseholdService {
    /// Creates a task, or returns the one this key made before. The server
    /// assigns the id.
    pub async fn create_task(&self, token: &str, new: CreateTask) -> Result<Task> {
        let user = self.authenticate(token).await?;
        let new = check(new)?;
        let change = self.inner.store.create_task(user.id, &new).await?;
        Ok(self.announce(change))
    }

    /// Ticks a task off, or back to open.
    pub async fn set_task_done(&self, token: &str, task: u64, done: bool) -> Result<Task> {
        let user = self.authenticate(token).await?;
        let change = self.inner.store.set_task_done(user.id, task, done).await?;
        Ok(self.announce(change))
    }

    /// The tasks the caller can see that changed after `since`.
    pub async fn tasks(&self, token: &str, since: u64) -> Result<TasksResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.tasks_since(user.id, since).await?)
    }

    /// Tells everyone who can see the task, if it changed.
    fn announce(&self, change: TaskChange) -> Task {
        if change.changed {
            // Fails only when nobody is connected.
            let _ = self.inner.task_events.send(Arc::new(TaskEvent {
                task: change.task.clone(),
                audience: change.audience,
            }));
        }
        change.task
    }
}
