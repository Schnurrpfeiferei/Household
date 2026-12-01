//! Mirrors of the core's view models for notes.

use app_core as core;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NoteRow {
    /// What the note events take.
    pub id: String,
    pub title: Option<String>,
    pub text: Option<String>,
    /// The title, or the first line of the text.
    pub heading: String,
    pub snippet: Option<String>,
    pub created_text: String,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotesView {
    /// The current space's notes that match the search, newest first.
    pub rows: Vec<NoteRow>,
    pub search: String,
    pub searching: bool,
}

impl From<core::NotesView> for NotesView {
    fn from(value: core::NotesView) -> Self {
        let core::NotesView {
            rows,
            search,
            searching,
        } = value;
        Self {
            rows: rows
                .into_iter()
                .map(
                    |core::NoteRow {
                         id,
                         title,
                         text,
                         heading,
                         snippet,
                         created_text,
                         waiting,
                     }| NoteRow {
                        id,
                        title,
                        text,
                        heading,
                        snippet,
                        created_text,
                        waiting,
                    },
                )
                .collect(),
            search,
            searching,
        }
    }
}
