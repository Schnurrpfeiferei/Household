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

use crate::protocol::UserId;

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

/// Shortest and longest interval of a recurring task, in whole days.
pub const MIN_REPEAT_DAYS: u16 = 1;
pub const MAX_REPEAT_DAYS: u16 = 365;

/// Path of a recurring task's check, to tick it off for a day or take that
/// back.
pub fn check_path(task: u64) -> String {
    format!("{TASKS_PATH}/{task}/check")
}

/// Path of a task's text and interval, to change them.
pub fn edit_path(task: u64) -> String {
    format!("{TASKS_PATH}/{task}/edit")
}

/// What a recurring task is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatKind {
    Chore,
    Maintenance,
    Plant,
    Pet,
}

/// What makes a task recur: it is due again `every_days` days after the day it
/// was last checked. Days are calendar days without a time of day, so a change
/// of clocks moves nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repeat {
    pub kind: RepeatKind,
    /// From [`MIN_REPEAT_DAYS`] to [`MAX_REPEAT_DAYS`].
    pub every_days: u16,
    /// `YYYY-MM-DD`: the day it was last checked. Empty until it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<String>,
    /// The day it was checked before `checked`, which taking the check back
    /// returns to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
}

/// The kind and interval of a recurring task, as a person sets them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRepeat {
    pub kind: RepeatKind,
    pub every_days: u16,
}

impl NewRepeat {
    pub fn is_valid(&self) -> bool {
        (MIN_REPEAT_DAYS..=MAX_REPEAT_DAYS).contains(&self.every_days)
    }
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
    /// Present on a recurring task, which is never `done`: checking it moves
    /// its due day instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// The task was deleted. Kept so that every device learns of it; clients
    /// drop it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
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
    /// Makes it a recurring task, never checked and so due at once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<NewRepeat>,
}

/// New text and interval of a task. Its space and checks stay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateTask {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Changes the kind and interval of a recurring task; refused for one that
    /// does not recur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<NewRepeat>,
}

/// Checks a recurring task or takes the check back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTask {
    /// `Some(day)`: checked on that day, as the person's device counts days.
    /// `None`: take back the last check.
    #[serde(default)]
    pub day: Option<String>,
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
