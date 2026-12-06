//! Plain-text notes that work without a connection, built like the to-do
//! tasks in [`crate::tasks`]: what this device knows of them, the changes made
//! here that the server has not seen yet, and the rules that turn both into
//! rows. No I/O happens here.
//!
//! A note made offline has no server id yet, so it is known here by the key
//! its create request carries. Everything made here and not yet sent sits in a
//! queue that is sent in order, and the screens show the server's notes with
//! the queue applied on top. The last change to reach the server wins. A
//! deleted note is kept as a tombstone from the server, so that a fetch tells
//! this device to drop it; it is never shown.

use std::collections::{BTreeMap, BTreeSet};

use i18n::Texts;
use protocol::note::{
    CreateNote, MAX_NOTE_TEXT_CHARS, MAX_NOTE_TITLE_CHARS, Note, NoteSpace, NotesResponse,
};
use protocol::{ErrorCode, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::profile::Device;
use crate::view::{NoteRow, NotesView};

/// Where this device keeps its copy.
pub(crate) const STORAGE_KEY: &str = "notes";

/// How many characters of the rest of a note a row shows.
const SNIPPET_CHARS: usize = 160;

/// Which note a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Server(u64),
    /// Made here; the server has not answered yet, or the answer is in
    /// `aliases`.
    Local(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create(CreateNote),
    Edit {
        target: Target,
        title: Option<String>,
        text: Option<String>,
    },
    Delete {
        target: Target,
    },
}

/// What to send next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Request {
    Create(CreateNote),
    Edit {
        note: u64,
        title: Option<String>,
        text: Option<String>,
    },
    Delete {
        note: u64,
    },
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Notes {
    /// Whether changes that wait to be sent may be shown yet. Set by the
    /// actor, so a quick send never flashes "not sent yet".
    #[serde(skip)]
    pub show_waiting: bool,
    /// Whose notes these are. Another person signing in starts afresh.
    pub user: Option<UserId>,
    /// As the server last told us, tombstones included.
    server: BTreeMap<u64, Note>,
    /// Changes made here, oldest first. The first may be on its way.
    queue: Vec<Change>,
    /// Everything visible with a version up to this is in `server`.
    pub since: u64,
    /// The households the notes were fetched for.
    households: BTreeSet<u64>,
    /// The ids the server gave to notes made here.
    aliases: BTreeMap<Uuid, u64>,
    /// What the person is searching for. Kept on the device only for the run.
    #[serde(skip)]
    pub search: String,
    #[serde(skip)]
    pub unreachable: bool,
    #[serde(skip)]
    pub sending: bool,
    #[serde(skip)]
    pub fetching: bool,
    /// A fetch is wanted: after connecting, and after a household was joined.
    #[serde(skip)]
    pub fetch_due: bool,
}

/// A note as the screens see it: the server's with the queue applied.
struct Item {
    target: Target,
    space: NoteSpace,
    title: Option<String>,
    text: Option<String>,
    created: u64,
    waiting: bool,
    /// Creation order, for ties.
    order: u64,
}

/// Why a note cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Neither a title nor text.
    Empty,
    Title,
    Text,
}

impl Refusal {
    pub fn code(self) -> ErrorCode {
        match self {
            Self::Empty => ErrorCode::NoteEmpty,
            Self::Title => ErrorCode::InvalidName,
            Self::Text => ErrorCode::NoteTextTooLong,
        }
    }
}

/// Trims what was entered, treats white space as nothing, and checks that a
/// note is left with something in it.
fn tidy(
    title: Option<String>,
    text: Option<String>,
) -> Result<(Option<String>, Option<String>), Refusal> {
    let trim = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let (title, text) = (trim(title), trim(text));
    if title.is_none() && text.is_none() {
        return Err(Refusal::Empty);
    }
    if title.as_ref().is_some_and(|t| {
        t.chars().count() > MAX_NOTE_TITLE_CHARS || t.chars().any(char::is_control)
    }) {
        return Err(Refusal::Title);
    }
    if text
        .as_ref()
        .is_some_and(|t| t.chars().count() > MAX_NOTE_TEXT_CHARS)
    {
        return Err(Refusal::Text);
    }
    Ok((title, text))
}

impl Notes {
    /// How many changes wait to be sent.
    /// How many changes wait to be sent, whether or not they show yet.
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// How many waiting changes are to be shown.
    pub fn waiting(&self) -> usize {
        if self.show_waiting {
            self.queue.len()
        } else {
            0
        }
    }

    /// Starts afresh unless these are `user`'s notes.
    pub fn belong_to(&mut self, user: UserId) {
        if self.user != Some(user) {
            *self = Self {
                user: Some(user),
                ..Self::default()
            };
        }
    }

    /// Checks what was entered and queues a new note made at `now_ms`.
    pub fn add(
        &mut self,
        space: NoteSpace,
        title: Option<String>,
        text: Option<String>,
        now_ms: u64,
    ) -> Result<(), Refusal> {
        let (title, text) = tidy(title, text)?;
        self.queue.push(Change::Create(CreateNote {
            key: Uuid::new_v4(),
            space,
            created: now_ms,
            title,
            text,
        }));
        Ok(())
    }

    /// Checks what was entered and queues replacing a note's title and text.
    pub fn edit(
        &mut self,
        target: Target,
        title: Option<String>,
        text: Option<String>,
    ) -> Result<(), Refusal> {
        let (title, text) = tidy(title, text)?;
        let target = self.resolve(target);
        self.queue.push(Change::Edit {
            target,
            title,
            text,
        });
        Ok(())
    }

    pub fn delete(&mut self, target: Target) {
        let target = self.resolve(target);
        self.queue.push(Change::Delete { target });
    }

    /// The note a row stands for, by the id its row carried, if it is still
    /// there.
    pub fn target(&self, id: &str) -> Option<Target> {
        let target = self.resolve(parse_target(id)?);
        self.items()
            .iter()
            .any(|item| item.target == target)
            .then_some(target)
    }

    fn resolve(&self, target: Target) -> Target {
        match target {
            Target::Local(key) => self
                .aliases
                .get(&key)
                .map_or(target, |&id| Target::Server(id)),
            Target::Server(_) => target,
        }
    }

    /// The change to send next, or `None` with an empty queue. A change to a
    /// note that was never created, because the server refused it, is dropped.
    pub fn next_request(&mut self) -> Option<Request> {
        loop {
            let request = match self.queue.first()? {
                Change::Create(create) => Request::Create(create.clone()),
                Change::Edit {
                    target,
                    title,
                    text,
                } => match self.resolve(*target) {
                    Target::Server(note) => Request::Edit {
                        note,
                        title: title.clone(),
                        text: text.clone(),
                    },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
                Change::Delete { target } => match self.resolve(*target) {
                    Target::Server(note) => Request::Delete { note },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
            };
            return Some(request);
        }
    }

    /// The server took the first change in the queue and answered with the note.
    pub fn sent(&mut self, note: Note) {
        if let Some(Change::Create(create)) = self.queue.first() {
            self.aliases.insert(create.key, note.id);
        }
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
        self.merge(note);
    }

    /// The server refused the first change for good.
    pub fn refused(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }

    /// Takes a note from the server if it is newer than ours.
    pub fn merge(&mut self, note: Note) {
        if self
            .server
            .get(&note.id)
            .is_none_or(|known| known.version < note.version)
        {
            self.server.insert(note.id, note);
        }
    }

    /// Takes a fetched list of changes.
    pub fn fetched(&mut self, response: NotesResponse) {
        for note in response.notes {
            self.merge(note);
        }
        self.since = self.since.max(response.head);
    }

    /// Forgets what belongs to households this person is no longer in, and
    /// asks for everything again after joining one.
    pub fn households_are(&mut self, ids: &[u64]) {
        let now: BTreeSet<u64> = ids.iter().copied().collect();
        if now == self.households {
            return;
        }
        let gone = |space: &NoteSpace| matches!(space, NoteSpace::Household(h) if !now.contains(h));
        self.server.retain(|_, n| !gone(&n.space));
        self.queue.retain(|change| match change {
            Change::Create(create) => !gone(&create.space),
            Change::Edit { .. } | Change::Delete { .. } => true,
        });
        if now.iter().any(|h| !self.households.contains(h)) {
            self.since = 0;
            self.fetch_due = true;
        }
        self.households = now;
    }

    fn items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .server
            .values()
            .filter(|n| !n.deleted)
            .map(|n| Item {
                target: Target::Server(n.id),
                space: n.space,
                title: n.title.clone(),
                text: n.text.clone(),
                created: n.created,
                waiting: false,
                order: n.id,
            })
            .collect();
        let mut local = u64::MAX / 2;
        for change in &self.queue {
            match change {
                Change::Create(create) => {
                    local += 1;
                    items.push(Item {
                        target: Target::Local(create.key),
                        space: create.space,
                        title: create.title.clone(),
                        text: create.text.clone(),
                        created: create.created,
                        waiting: true,
                        order: local,
                    });
                }
                Change::Edit {
                    target,
                    title,
                    text,
                } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.title = title.clone();
                        item.text = text.clone();
                        item.waiting = true;
                    }
                }
                Change::Delete { target } => {
                    let target = self.resolve(*target);
                    items.retain(|i| i.target != target);
                }
            }
        }
        if !self.show_waiting {
            items.iter_mut().for_each(|i| i.waiting = false);
        }
        items
    }

    /// What the screens draw: the notes of `space` that match the search,
    /// newest first.
    pub fn view(&self, space: NoteSpace, device: &Device, texts: &Texts) -> NotesView {
        let needle = self.search.trim().to_lowercase();
        let mut shown: Vec<Item> = self
            .items()
            .into_iter()
            .filter(|i| i.space == space)
            .filter(|i| {
                needle.is_empty()
                    || [&i.title, &i.text]
                        .into_iter()
                        .flatten()
                        .any(|part| part.to_lowercase().contains(&needle))
            })
            .collect();
        shown.sort_by_key(|i| std::cmp::Reverse((i.created, i.order)));
        NotesView {
            rows: shown.iter().map(|i| row(i, device, texts)).collect(),
            search: self.search.clone(),
            searching: !needle.is_empty(),
        }
    }
}

/// The first line of a text that has one, and what follows it.
fn split_first_line(text: &str) -> (&str, &str) {
    match text.split_once('\n') {
        Some((first, rest)) => (first.trim(), rest.trim()),
        None => (text.trim(), ""),
    }
}

fn row(item: &Item, device: &Device, texts: &Texts) -> NoteRow {
    let text = item.text.as_deref().unwrap_or("");
    // A missing title is stood in for by the first line of the text, which is
    // then not repeated below it.
    let (heading, rest) = match &item.title {
        Some(title) => (title.clone(), text),
        None => {
            let (first, rest) = split_first_line(text);
            (first.to_owned(), rest)
        }
    };
    let snippet: String = rest.chars().take(SNIPPET_CHARS).collect();
    NoteRow {
        id: target_id(item.target),
        title: item.title.clone(),
        text: item.text.clone(),
        heading,
        snippet: (!snippet.is_empty()).then_some(snippet),
        created_text: device.date_time(item.created, texts).unwrap_or_default(),
        waiting: item.waiting,
    }
}

/// The id a row carries.
fn target_id(target: Target) -> String {
    match target {
        Target::Server(id) => format!("s{id}"),
        Target::Local(key) => format!("l{}", key.simple()),
    }
}

fn parse_target(id: &str) -> Option<Target> {
    if let Some(rest) = id.strip_prefix('s') {
        rest.parse().ok().map(Target::Server)
    } else {
        let rest = id.strip_prefix('l')?;
        Uuid::parse_str(rest).ok().map(Target::Local)
    }
}
