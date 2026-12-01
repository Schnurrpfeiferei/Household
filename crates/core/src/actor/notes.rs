//! What the actor does for notes: keeps them on the device, sends the queued
//! changes one at a time in order, fetches what changed elsewhere, and takes
//! live changes in. It follows `tasks.rs`.

use protocol::UserId;
use protocol::note::{self, Note, NoteSpace, NotesResponse, UpdateNote};

use super::{Actor, Failure, Msg};
use crate::notes::{Notes, Request, STORAGE_KEY};
use crate::notice::{Notice, Reason};
use crate::view::NotesView;
use i18n::Texts;

/// Whether sending the same thing again later can work.
fn worth_retrying(reason: Reason) -> bool {
    use protocol::ErrorCode;
    match reason {
        Reason::Unreachable | Reason::Unreadable => true,
        Reason::Status(status) => status >= 500 || status == 408 || status == 429,
        Reason::Code(code) => matches!(code, ErrorCode::RateLimited | ErrorCode::Internal),
    }
}

impl Actor {
    /// Takes up the notes kept on this device, which need no connection.
    pub(super) async fn load_notes(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(STORAGE_KEY).await {
            // Unreadable, perhaps from a newer build, starts afresh.
            self.notes = serde_json::from_str(&saved).unwrap_or_default();
        }
    }

    async fn save_notes(&self) {
        let saved = match serde_json::to_string(&self.notes) {
            Ok(saved) => saved,
            Err(e) => return tracing::error!(error = %e, "could not encode the notes"),
        };
        if let Err(e) = self.deps.storage.set(STORAGE_KEY, &saved).await {
            tracing::warn!(error = %e, "could not save the notes");
        }
    }

    pub(super) async fn forget_notes(&mut self) {
        self.notes = Notes::default();
        if let Err(e) = self.deps.storage.remove(STORAGE_KEY).await {
            tracing::warn!(error = %e, "could not forget the notes");
        }
    }

    /// The signed-in person's notes are the ones kept here, or else none.
    pub(super) fn notes_for(&mut self, user: UserId) {
        self.notes.belong_to(user);
    }

    /// The space new notes go into, and whose notes are shown.
    fn note_space(&self) -> NoteSpace {
        self.households
            .current()
            .map_or(NoteSpace::Personal, |h| NoteSpace::Household(h.id))
    }

    /// What the note screens show. Whether the device is offline and what
    /// waits to be sent is told once, in the tasks view, for both.
    pub(super) fn notes_view(&self, texts: &Texts) -> NotesView {
        self.notes.view(self.note_space(), &self.device, texts)
    }

    pub(super) async fn add_note(&mut self, title: Option<String>, text: Option<String>) {
        if self.token.is_none() {
            return;
        }
        let space = self.note_space();
        let now = self.deps.clock.now_ms();
        match self.notes.add(space, title, text, now) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::NoteNotSaved(refusal.code()));
                return;
            }
        }
        self.save_notes().await;
        self.sync_notes();
    }

    pub(super) async fn edit_note(
        &mut self,
        id: &str,
        title: Option<String>,
        text: Option<String>,
    ) {
        let Some(target) = self.notes.target(id) else {
            return;
        };
        match self.notes.edit(target, title, text) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::NoteNotSaved(refusal.code()));
                return;
            }
        }
        self.save_notes().await;
        self.sync_notes();
    }

    pub(super) async fn delete_note(&mut self, id: &str) {
        let Some(target) = self.notes.target(id) else {
            return;
        };
        self.notes.delete(target);
        self.save_notes().await;
        self.sync_notes();
    }

    /// Starts whatever there is to do for the server: fetch what changed, and
    /// send the next queued change. Failures wait for the next tick.
    pub(super) fn sync_notes(&mut self) {
        if self.token.is_none() || self.background {
            return;
        }
        let session = self.session;
        if self.notes.fetch_due && !self.notes.fetching {
            self.notes.fetch_due = false;
            self.notes.fetching = true;
            let request = self.get(&note::notes_since_path(self.notes.since));
            self.call(request, move |result| Msg::NotesFetched { session, result });
        }
        if self.notes.sending {
            return;
        }
        let Some(next) = self.notes.next_request() else {
            return;
        };
        self.notes.sending = true;
        let request = match next {
            Request::Create(create) => {
                self.post(note::NOTES_PATH, serde_json::to_string(&create), true)
            }
            Request::Edit { note, title, text } => self.put(
                &note::note_path(note),
                serde_json::to_string(&UpdateNote { title, text }),
            ),
            Request::Delete { note } => self.delete(&note::note_path(note)),
        };
        self.call(request, move |result| Msg::NoteSent { session, result });
    }

    pub(super) async fn note_sent(&mut self, result: Result<Note, Failure>) {
        self.notes.sending = false;
        self.notes.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(note) => {
                self.notes.sent(note);
                self.save_notes().await;
                self.sync_notes();
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            // Sent again at the next tick; the key makes a create safe, and
            // an edit or delete repeated gives the same result.
            Err(Failure::Other(reason)) if worth_retrying(reason) => {}
            Err(Failure::Other(reason)) => {
                self.notes.refused();
                self.error = Some(Notice::NoteRefused(reason));
                self.save_notes().await;
                self.sync_notes();
            }
        }
    }

    pub(super) async fn notes_fetched(&mut self, result: Result<NotesResponse, Failure>) {
        self.notes.fetching = false;
        self.notes.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(response) => {
                self.notes.fetched(response);
                self.save_notes().await;
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(_)) => self.notes.fetch_due = true,
        }
    }

    /// A note changed elsewhere, or here on another device.
    pub(super) async fn note_changed(&mut self, note: Note) {
        self.notes.merge(note);
        self.save_notes().await;
    }

    /// The households were listed or changed: forget what belonged to those
    /// left, and fetch the notes of those joined.
    pub(super) async fn notes_households(&mut self) {
        let ids: Vec<u64> = self
            .households
            .list
            .iter()
            .flatten()
            .map(|h| h.id)
            .collect();
        self.notes.households_are(&ids);
        self.save_notes().await;
        self.sync_notes();
    }
}
