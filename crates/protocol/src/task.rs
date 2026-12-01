//! To-do tasks. A task is personal (only its owner sees it) or belongs to a
//! household (every member sees and changes it). Something the caller may not
//! see is answered like something that does not exist.
//!
//! The server assigns every task's id. A device that creates a task offline has
//! no id yet, so it sends a [`CreateTask::key`]: a random value of its own that
//! only makes retries safe. Sending a key again returns the task it already
//! made and creates nothing. Keys are never an identity and are kept per
//! account, so nobody else's key can collide with or reveal one.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::UserId;

/// Lists the tasks changed since a version, and creates one.
pub const TASKS_PATH: &str = "/api/tasks";

/// Longest title, in Unicode scalar values.
pub const MAX_TASK_TITLE_CHARS: usize = 200;

/// Longest note, in Unicode scalar values.
pub const MAX_TASK_NOTE_CHARS: usize = 2000;

/// Path of one task, to change whether it is done.
pub fn task_path(task: u64) -> String {
    format!("{TASKS_PATH}/{task}")
}

/// Path of the task list from a version on, including the query string.
pub fn tasks_since_path(since: u64) -> String {
    format!("{TASKS_PATH}?since={since}")
}

/// Whose a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum TaskSpace {
    Personal,
    Household(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Assigned by the server.
    pub id: u64,
    pub space: TaskSpace,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `YYYY-MM-DD`, a day without a time of day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// A member of the household. Always empty for a personal task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<UserId>,
    pub done: bool,
    /// Position of the latest change to this task in the server's order of
    /// changes. A higher version replaces a lower one: the last change to reach
    /// the server wins.
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTask {
    /// Makes sending this request again safe; see the module text.
    pub key: Uuid,
    pub space: TaskSpace,
    /// From 1 to [`MAX_TASK_TITLE_CHARS`] characters.
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<UserId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetTaskDone {
    pub done: bool,
}

/// What a client asking for changes gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasksResponse {
    /// Every visible task whose version is above `since`, lowest version first.
    pub tasks: Vec<Task>,
    /// The highest version the server has assigned at the time of the answer.
    pub head: u64,
}

/// Query parameters of a task list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasksQuery {
    /// Only tasks with a higher version. Zero, or absent, asks for all.
    #[serde(default)]
    pub since: u64,
}
