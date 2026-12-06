//! Contacts that work without a connection. Built like the to-do tasks (see
//! `tasks.rs`): what this device knows, a queue of changes the server has not
//! seen, and the rules that turn both into rows. No I/O happens here.
//!
//! A contact deleted on the server stays there as an empty record, so a device
//! that was offline learns of it; here it is kept and never shown.

use std::collections::{BTreeMap, BTreeSet};

use i18n::{Texts, Value};
use protocol::contact::{
    Contact, ContactFields, ContactProblem, ContactsResponse, CreateContact, call_link, email_link,
};
use protocol::task::TaskSpace;
use protocol::{ErrorCode, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::view::{ContactRow, ContactsView, SyncView};

/// Where this device keeps its copy.
pub(crate) const STORAGE_KEY: &str = "contacts";

/// Which contact a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Server(u64),
    /// Made here; the server has not answered yet, or the answer is in
    /// `aliases`.
    Local(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create(CreateContact),
    Update {
        target: Target,
        fields: ContactFields,
    },
    Delete {
        target: Target,
    },
}

/// What to send next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Request {
    Create(CreateContact),
    Update { contact: u64, fields: ContactFields },
    Delete { contact: u64 },
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Contacts {
    /// Whether changes that wait to be sent may be shown yet. Set by the
    /// actor, so a quick send never flashes "not sent yet".
    #[serde(skip)]
    pub show_waiting: bool,
    /// Whose contacts these are. Another person signing in starts afresh.
    pub user: Option<UserId>,
    /// As the server last told us, deleted ones included.
    server: BTreeMap<u64, Contact>,
    /// Changes made here, oldest first. The first may be on its way.
    queue: Vec<Change>,
    /// Everything visible with a version up to this is in `server`.
    pub since: u64,
    /// The households the contacts were fetched for.
    households: BTreeSet<u64>,
    /// The ids the server gave to contacts made here.
    aliases: BTreeMap<Uuid, u64>,
    /// How many adds and edits were accepted since the app started.
    #[serde(skip)]
    pub saved: u32,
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

/// A contact as the screens see it: the server's with the queue applied.
struct Item {
    target: Target,
    space: TaskSpace,
    fields: ContactFields,
    waiting: bool,
    order: u64,
}

/// Why a contact cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal(pub ErrorCode);

impl From<ContactProblem> for Refusal {
    fn from(problem: ContactProblem) -> Self {
        Self(match problem {
            ContactProblem::Name => ErrorCode::InvalidName,
            ContactProblem::TooLong => ErrorCode::ContactFieldTooLong,
            ContactProblem::Phone => ErrorCode::InvalidContactPhone,
            ContactProblem::Email => ErrorCode::InvalidContactEmail,
        })
    }
}

impl Contacts {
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

    /// Starts afresh unless these are `user`'s contacts.
    pub fn belong_to(&mut self, user: UserId) {
        if self.user != Some(user) {
            *self = Self {
                user: Some(user),
                ..Self::default()
            };
        }
    }

    /// Checks what was entered and queues a new contact.
    pub fn add(&mut self, space: TaskSpace, mut fields: ContactFields) -> Result<(), Refusal> {
        fields.tidy()?;
        self.saved = self.saved.wrapping_add(1);
        self.queue.push(Change::Create(CreateContact {
            key: Uuid::new_v4(),
            space,
            fields,
        }));
        Ok(())
    }

    /// Checks what was entered and queues replacing the fields of a contact.
    pub fn edit(&mut self, target: Target, mut fields: ContactFields) -> Result<(), Refusal> {
        fields.tidy()?;
        let target = self.resolve(target);
        self.saved = self.saved.wrapping_add(1);
        self.queue.push(Change::Update { target, fields });
        Ok(())
    }

    /// Queues deleting a contact.
    pub fn delete(&mut self, target: Target) {
        let target = self.resolve(target);
        self.queue.push(Change::Delete { target });
    }

    /// The contact a row stands for, by the id its row carried, if it is still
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
    /// contact that was never created, because the server refused it, is
    /// dropped.
    pub fn next_request(&mut self) -> Option<Request> {
        loop {
            let request = match self.queue.first()? {
                Change::Create(create) => Request::Create(create.clone()),
                Change::Update { target, fields } => match self.resolve(*target) {
                    Target::Server(contact) => Request::Update {
                        contact,
                        fields: fields.clone(),
                    },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
                Change::Delete { target } => match self.resolve(*target) {
                    Target::Server(contact) => Request::Delete { contact },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
            };
            return Some(request);
        }
    }

    /// The server took the first change in the queue and answered with the
    /// contact.
    pub fn sent(&mut self, contact: Contact) {
        if let Some(Change::Create(create)) = self.queue.first() {
            self.aliases.insert(create.key, contact.id);
        }
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
        self.merge(contact);
    }

    /// The server refused the first change for good.
    pub fn refused(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }

    /// Takes a contact from the server if it is newer than ours.
    pub fn merge(&mut self, contact: Contact) {
        if self
            .server
            .get(&contact.id)
            .is_none_or(|known| known.version < contact.version)
        {
            self.server.insert(contact.id, contact);
        }
    }

    /// Takes a fetched list of changes.
    pub fn fetched(&mut self, response: ContactsResponse) {
        for contact in response.contacts {
            self.merge(contact);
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
        let gone = |space: &TaskSpace| matches!(space, TaskSpace::Household(h) if !now.contains(h));
        self.server.retain(|_, c| !gone(&c.space));
        self.queue.retain(|change| match change {
            Change::Create(create) => !gone(&create.space),
            Change::Update { .. } | Change::Delete { .. } => true,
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
            .filter(|c| !c.deleted)
            .map(|c| Item {
                target: Target::Server(c.id),
                space: c.space,
                fields: c.fields.clone(),
                waiting: false,
                order: c.id,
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
                        fields: create.fields.clone(),
                        waiting: true,
                        order: local,
                    });
                }
                Change::Update { target, fields } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.fields = fields.clone();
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

    /// What the screens draw: the contacts of the current `space` that match
    /// `query`, by name.
    pub fn view(
        &self,
        space: TaskSpace,
        query: &str,
        texts: &Texts,
        sync: SyncView,
    ) -> ContactsView {
        let mut home: Vec<Item> = self
            .items()
            .into_iter()
            .filter(|i| i.space == space)
            .collect();
        let total = u32::try_from(home.len()).unwrap_or(u32::MAX);
        let query = query.trim();
        home.retain(|item| matches(&item.fields, query));
        home.sort_by(|a, b| {
            (a.fields.name.to_lowercase(), a.order).cmp(&(b.fields.name.to_lowercase(), b.order))
        });
        ContactsView {
            rows: home.iter().map(|item| row(item, texts)).collect(),
            total,
            saved: self.saved,
            sync,
        }
    }
}

/// Whether `query` is found in any field. Letters ignore case; a phone number
/// is also found by its digits however it is written.
fn matches(fields: &ContactFields, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let needle = query.to_lowercase();
    let digits: String = query.chars().filter(char::is_ascii_digit).collect();
    let text = |value: &Option<String>| {
        value
            .as_deref()
            .is_some_and(|v| v.to_lowercase().contains(&needle))
    };
    fields.name.to_lowercase().contains(&needle)
        || text(&fields.role)
        || text(&fields.phone)
        || text(&fields.email)
        || text(&fields.note)
        || (!digits.is_empty()
            && fields.phone.as_deref().is_some_and(|p| {
                p.chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>()
                    .contains(&digits)
            }))
}

fn row(item: &Item, texts: &Texts) -> ContactRow {
    let name = || ("name", Value::Text(item.fields.name.clone()));
    ContactRow {
        id: target_id(item.target),
        name: item.fields.name.clone(),
        role: item.fields.role.clone(),
        phone: item.fields.phone.clone(),
        email: item.fields.email.clone(),
        note: item.fields.note.clone(),
        call_link: item.fields.phone.as_deref().map(call_link),
        email_link: item.fields.email.as_deref().map(email_link),
        waiting: item.waiting,
        call_label: texts.format("contacts-call", &[name()]),
        email_label: texts.format("contacts-write", &[name()]),
        edit_label: texts.format("contacts-edit-named", &[name()]),
        delete_label: texts.format("contacts-delete-named", &[name()]),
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
