//! Who did what: the household's recent chores, newest first, and how many
//! each person did. Read only; the server writes the log when a household task
//! is ticked or a recurring one is checked.

use serde::{Deserialize, Serialize};

use super::types::UserId;

pub const ACTIVITY_PATH: &str = "/api/activity";

/// The most days of history one request asks for.
pub const MAX_ACTIVITY_DAYS: u32 = 31;
/// The most entries one answer lists.
pub const MAX_ACTIVITY_ENTRIES: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityQuery {
    /// How many days back, from 1 to [`MAX_ACTIVITY_DAYS`]. Absent means 7.
    #[serde(default)]
    pub days: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub household: u64,
    pub user: UserId,
    pub task: u64,
    pub title: String,
    /// Seconds since 1970-01-01 UTC.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityCount {
    pub household: u64,
    pub user: UserId,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityResponse {
    /// The newest entries, at most [`MAX_ACTIVITY_ENTRIES`].
    pub entries: Vec<ActivityEntry>,
    /// Chores per person and household over the whole period.
    pub counts: Vec<ActivityCount>,
    /// The server's time, in seconds, so a device with a wrong clock still groups by day.
    pub now: i64,
}
