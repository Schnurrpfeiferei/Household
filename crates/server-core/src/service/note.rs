//! Notes. Who may see or change one is decided in the store, in the same step
//! as the change.

use std::sync::Arc;

use protocol::note::{
    CreateNote, MAX_NOTE_TEXT_CHARS, MAX_NOTE_TITLE_CHARS, Note, NotesResponse, UpdateNote,
};

use super::{HouseholdService, NoteEvent, Result, ServiceError};
use crate::NoteChange;

/// Tidies a title and a text and checks them: both are trimmed, one that is
/// only white space is none, and at least one must remain.
fn check(title: Option<String>, text: Option<String>) -> Result<(Option<String>, Option<String>)> {
    let tidy = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let (title, text) = (tidy(title), tidy(text));
    if title.is_none() && text.is_none() {
        return Err(ServiceError::NoteEmpty);
    }
    if let Some(title) = &title
        && (title.chars().count() > MAX_NOTE_TITLE_CHARS || title.chars().any(char::is_control))
    {
        return Err(ServiceError::InvalidName);
    }
    if text
        .as_ref()
        .is_some_and(|t| t.chars().count() > MAX_NOTE_TEXT_CHARS)
    {
        return Err(ServiceError::NoteTextTooLong);
    }
    Ok((title, text))
}

impl HouseholdService {
    /// Creates a note, or returns the one this key made before.
    pub async fn create_note(&self, token: &str, mut new: CreateNote) -> Result<Note> {
        let user = self.authenticate(token).await?;
        (new.title, new.text) = check(new.title, new.text)?;
        let change = self.inner.store.create_note(user.id, &new).await?;
        Ok(self.announce_note(change))
    }

    /// Replaces the title and text of a note.
    pub async fn update_note(&self, token: &str, note: u64, to: UpdateNote) -> Result<Note> {
        let user = self.authenticate(token).await?;
        let (title, text) = check(to.title, to.text)?;
        let to = UpdateNote { title, text };
        let change = self.inner.store.update_note(user.id, note, &to).await?;
        Ok(self.announce_note(change))
    }

    pub async fn delete_note(&self, token: &str, note: u64) -> Result<Note> {
        let user = self.authenticate(token).await?;
        let change = self.inner.store.delete_note(user.id, note).await?;
        Ok(self.announce_note(change))
    }

    /// The notes the caller can see that changed after `since`.
    pub async fn notes(&self, token: &str, since: u64) -> Result<NotesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.notes_since(user.id, since).await?)
    }

    /// Tells everyone who can see the note, if it changed.
    fn announce_note(&self, change: NoteChange) -> Note {
        if change.changed {
            // Fails only when nobody is connected.
            let _ = self.inner.note_events.send(Arc::new(NoteEvent {
                note: change.note.clone(),
                audience: change.audience,
            }));
        }
        change.note
    }
}
