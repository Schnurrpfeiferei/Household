//! To-do tasks. Who may see or change one is decided in the store, in the same
//! step as the change.

use crate::protocol::quest::QuestKind;
use crate::protocol::task::{
    CreateTask, MAX_TASK_NOTE_CHARS, MAX_TASK_TITLE_CHARS, Task, TasksResponse, UpdateTask,
};
use jiff::civil::Date;

use super::{HouseholdService, Result, ServiceError};

/// Checks a new task and tidies its text: the title is trimmed, and a note that
/// is only white space is no note.
fn tidy(title: &mut String, note: &mut Option<String>) -> Result<()> {
    *title = title.trim().to_owned();
    let title_ok = (1..=MAX_TASK_TITLE_CHARS).contains(&title.chars().count())
        && !title.chars().any(char::is_control);
    if !title_ok {
        return Err(ServiceError::InvalidName);
    }
    *note = note
        .take()
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty());
    if note
        .as_ref()
        .is_some_and(|n| n.chars().count() > MAX_TASK_NOTE_CHARS)
    {
        return Err(ServiceError::NoteTooLong);
    }
    Ok(())
}

/// Whether `day` is a calendar day written `YYYY-MM-DD`.
fn is_day(day: &str) -> bool {
    // `Date` also reads forms like `+2026-01-02`; only the plain one is a day here.
    day.len() == 10
        && day.bytes().filter(|b| *b == b'-').count() == 2
        && day.parse::<Date>().is_ok()
}

fn check(mut new: CreateTask) -> Result<CreateTask> {
    tidy(&mut new.title, &mut new.note)?;
    if new.repeat.is_some_and(|r| !r.is_valid()) {
        return Err(ServiceError::InvalidInterval);
    }
    if new.repeat.is_some() && (new.due.is_some() || new.assignee.is_some()) {
        return Err(ServiceError::InvalidInterval);
    }
    if new.due.as_deref().is_some_and(|due| !is_day(due)) {
        return Err(ServiceError::InvalidDueDay);
    }
    Ok(new)
}

impl HouseholdService {
    /// Creates a task, or returns the one this key made before. The server
    /// assigns the id.
    pub async fn create_task(&self, token: &str, new: CreateTask) -> Result<Task> {
        let user = self.authenticate(token).await?;
        let new = check(new)?;
        let change = self.store.create_task(user.id, &new).await?;
        Ok(change.task)
    }

    /// Keeps the log of who did what: a tick adds a row, taking it back removes one.
    /// A failure is no reason to refuse the tick.
    async fn note_chore(&self, user: crate::protocol::UserId, task: &Task, done: bool) {
        let result = if done {
            self.store.log_chore(user, task.id, &task.title).await
        } else {
            self.store.unlog_chore(user, task.id).await
        };
        if let Err(error) = result {
            tracing::debug!(%error, "could not log the chore");
        }
    }

    /// Ticks a task off, or back to open.
    pub async fn set_task_done(&self, token: &str, task: u64, done: bool) -> Result<Task> {
        let user = self.authenticate(token).await?;
        let change = self.store.set_task_done(user.id, task, done).await?;
        if change.changed {
            self.note_chore(user.id, &change.task, done).await;
        }
        if done {
            self.quest_event(user.id, QuestKind::TaskDone, change.task.id)
                .await;
        }
        Ok(change.task)
    }

    /// Changes the text of a task and the interval of a recurring one.
    pub async fn update_task(
        &self,
        token: &str,
        task: u64,
        mut update: UpdateTask,
    ) -> Result<Task> {
        let user = self.authenticate(token).await?;
        tidy(&mut update.title, &mut update.note)?;
        if update.repeat.is_some_and(|r| !r.is_valid()) {
            return Err(ServiceError::InvalidInterval);
        }
        let change = self.store.update_task(user.id, task, &update).await?;
        Ok(change.task)
    }

    /// Checks a recurring task on a day, or takes the last check back.
    pub async fn check_task(&self, token: &str, task: u64, day: Option<String>) -> Result<Task> {
        let user = self.authenticate(token).await?;
        if day.as_deref().is_some_and(|d| !is_day(d)) {
            return Err(ServiceError::InvalidDueDay);
        }
        let change = self.store.check_task(user.id, task, day.as_deref()).await?;
        if change.changed {
            self.note_chore(user.id, &change.task, day.is_some()).await;
        }
        if day.is_some() {
            self.quest_event(user.id, QuestKind::RoutineDone, change.task.id)
                .await;
        }
        Ok(change.task)
    }

    pub async fn delete_task(&self, token: &str, task: u64) -> Result<Task> {
        let user = self.authenticate(token).await?;
        let change = self.store.delete_task(user.id, task).await?;
        Ok(change.task)
    }

    /// The tasks the caller can see that changed after `since`.
    pub async fn tasks(&self, token: &str, since: u64) -> Result<TasksResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.tasks_since(user.id, since).await?)
    }
}
