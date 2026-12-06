//! Plain-text notes. A note is personal (only its owner sees it) or belongs to
//! a household (every member sees and changes it). Something the caller may
//! not see is answered like something that does not exist.
//!
//! As with tasks, the server assigns every id and a create carries a
//! [`CreateNote::key`] that only makes retries safe. A delete keeps the note
//! as a tombstone with a new version, so that devices that were offline learn
//! of it; its text is gone.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::task::TaskSpace;

/// Lists the notes changed since a version, and creates one.
pub const NOTES_PATH: &str = "/api/notes";

/// Longest title, in Unicode scalar values.
pub const MAX_NOTE_TITLE_CHARS: usize = 200;

/// Longest text, in Unicode scalar values.
pub const MAX_NOTE_TEXT_CHARS: usize = 20000;

/// Whose a note is. The same as for tasks.
pub type NoteSpace = TaskSpace;

/// Path of one note, to change or delete it.
pub fn note_path(note: u64) -> String {
    format!("{NOTES_PATH}/{note}")
}

/// Path of the note list from a version on, including the query string.
pub fn notes_since_path(since: u64) -> String {
    format!("{NOTES_PATH}?since={since}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Assigned by the server.
    pub id: u64,
    pub space: NoteSpace,
    /// At least one of `title` and `text` is set, unless `deleted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// When the note was made, in milliseconds since the Unix epoch, as the
    /// device that made it said. Notes are listed newest first by it.
    pub created: u64,
    /// Deleted notes carry no title and no text.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deleted: bool,
    /// Position of the latest change to this note in the server's order of
    /// changes. A higher version replaces a lower one: the last change wins.
    pub version: u64,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateNote {
    /// Makes sending this request again safe.
    pub key: Uuid,
    pub space: NoteSpace,
    pub created: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Replaces the title and text of a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// What a client asking for changes gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesResponse {
    /// Every visible note, deleted ones included, whose version is above
    /// `since`, lowest version first.
    pub notes: Vec<Note>,
    /// The highest version assigned at the time of the answer.
    pub head: u64,
}

/// Query parameters of a note list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesQuery {
    #[serde(default)]
    pub since: u64,
}
