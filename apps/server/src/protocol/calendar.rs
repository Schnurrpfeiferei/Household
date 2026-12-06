//! Shared calendar. An entry has a title, a colour and a calendar day, and is
//! personal (only its owner sees it) or belongs to a household (every member
//! sees and changes it). Something the caller may not see is answered like
//! something that does not exist.
//!
//! A day is `YYYY-MM-DD`, with no time of day and no time zone, so an entry
//! stays on the same date everywhere. The server assigns every id; a device
//! that creates an entry offline sends a [`CreateEntry::key`] that makes
//! retries safe, as for tasks. A deleted entry stays as a tombstone with
//! [`CalendarEntry::deleted`] set, so that other devices learn of it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::UserId;
pub use crate::protocol::task::TaskSpace as EntrySpace;

/// Lists the entries changed since a version, and creates one.
pub const CALENDAR_PATH: &str = "/api/calendar";

/// Longest title, in Unicode scalar values.
pub const MAX_ENTRY_TITLE_CHARS: usize = 200;

/// The colours an entry may have: names of design tokens (`design/tokens.json`).
pub const ENTRY_COLORS: [&str; 4] = ["recipes", "cooking", "money", "home"];

/// Path of one entry, to change or delete it.
pub fn entry_path(entry: u64) -> String {
    format!("{CALENDAR_PATH}/{entry}")
}

/// Path of the entry list from a version on, including the query string.
pub fn entries_since_path(since: u64) -> String {
    format!("{CALENDAR_PATH}?since={since}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEntry {
    /// Assigned by the server.
    pub id: u64,
    pub space: EntrySpace,
    /// Who made it.
    pub owner: UserId,
    pub title: String,
    /// One of [`ENTRY_COLORS`].
    pub color: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    /// Deleted. Only the id, space and version still mean anything.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
    /// Position of the latest change in the server's order of changes. The
    /// last change to reach the server wins.
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateEntry {
    /// Makes sending this request again safe.
    pub key: Uuid,
    /// Cannot be changed later.
    pub space: EntrySpace,
    pub title: String,
    pub color: String,
    pub day: String,
}

/// Changes title, colour and day. The space stays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateEntry {
    pub title: String,
    pub color: String,
    pub day: String,
}

/// What a client asking for changes gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarResponse {
    /// Every visible entry whose version is above `since`, lowest first.
    pub entries: Vec<CalendarEntry>,
    /// The highest version assigned at the time of the answer.
    pub head: u64,
}

/// Query parameters of an entry list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarQuery {
    #[serde(default)]
    pub since: u64,
}
