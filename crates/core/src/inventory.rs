//! The home inventory, which works without a connection. Built like the to-do tasks (see
//! `tasks.rs`): what this device knows, a queue of changes the server has not
//! seen, and the rules that turn both into rows. No I/O happens here.
//!
//! An item deleted on the server stays there as an empty record, so a device
//! that was offline learns of it; here it is kept and never shown.

use std::collections::{BTreeMap, BTreeSet};

use i18n::{Texts, Value};
use protocol::inventory::{CreateItem, Item, ItemFields, ItemProblem, ItemsResponse, matches};
use protocol::task::TaskSpace;
use protocol::{ErrorCode, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::view::{InventoryRow, InventoryView, SyncView};

/// Where this device keeps its copy.
pub(crate) const STORAGE_KEY: &str = "inventory";

/// Which item a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Server(u64),
    /// Made here; the server has not answered yet, or the answer is in
    /// `aliases`.
    Local(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create(CreateItem),
    Update { target: Target, fields: ItemFields },
    Delete { target: Target },
}

/// What to send next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Request {
    Create(CreateItem),
    Update { item: u64, fields: ItemFields },
    Delete { item: u64 },
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Inventory {
    /// Whether changes that wait to be sent may be shown yet. Set by the
    /// actor, so a quick send never flashes "not sent yet".
    #[serde(skip)]
    pub show_waiting: bool,
    /// Whose items these are. Another person signing in starts afresh.
    pub user: Option<UserId>,
    /// As the server last told us, deleted ones included.
    server: BTreeMap<u64, Item>,
    /// Changes made here, oldest first. The first may be on its way.
    queue: Vec<Change>,
    /// Everything visible with a version up to this is in `server`.
    pub since: u64,
    /// The households the items were fetched for.
    households: BTreeSet<u64>,
    /// The ids the server gave to items made here.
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

/// A item as the screens see it: the server's with the queue applied.
struct Entry {
    target: Target,
    space: TaskSpace,
    fields: ItemFields,
    waiting: bool,
    order: u64,
}

/// Why a item cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal(pub ErrorCode);

impl From<ItemProblem> for Refusal {
    fn from(problem: ItemProblem) -> Self {
        Self(match problem {
            ItemProblem::Name => ErrorCode::InvalidName,
            ItemProblem::TooLong => ErrorCode::ItemFieldTooLong,
            ItemProblem::Quantity => ErrorCode::InvalidItemQuantity,
        })
    }
}

impl Inventory {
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

    /// Starts afresh unless these are `user`'s items.
    pub fn belong_to(&mut self, user: UserId) {
        if self.user != Some(user) {
            *self = Self {
                user: Some(user),
                ..Self::default()
            };
        }
    }

    /// Checks what was entered and queues a new item.
    pub fn add(&mut self, space: TaskSpace, mut fields: ItemFields) -> Result<(), Refusal> {
        fields.tidy()?;
        self.saved = self.saved.wrapping_add(1);
        self.queue.push(Change::Create(CreateItem {
            key: Uuid::new_v4(),
            space,
            fields,
        }));
        Ok(())
    }

    /// Checks what was entered and queues replacing the fields of a item.
    pub fn edit(&mut self, target: Target, mut fields: ItemFields) -> Result<(), Refusal> {
        fields.tidy()?;
        let target = self.resolve(target);
        self.saved = self.saved.wrapping_add(1);
        self.queue.push(Change::Update { target, fields });
        Ok(())
    }

    /// Queues deleting a item.
    pub fn delete(&mut self, target: Target) {
        let target = self.resolve(target);
        self.queue.push(Change::Delete { target });
    }

    /// The item a row stands for, by the id its row carried, if it is still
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
    /// item that was never created, because the server refused it, is
    /// dropped.
    pub fn next_request(&mut self) -> Option<Request> {
        loop {
            let request = match self.queue.first()? {
                Change::Create(create) => Request::Create(create.clone()),
                Change::Update { target, fields } => match self.resolve(*target) {
                    Target::Server(item) => Request::Update {
                        item,
                        fields: fields.clone(),
                    },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
                Change::Delete { target } => match self.resolve(*target) {
                    Target::Server(item) => Request::Delete { item },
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
    /// item.
    pub fn sent(&mut self, item: Item) {
        if let Some(Change::Create(create)) = self.queue.first() {
            self.aliases.insert(create.key, item.id);
        }
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
        self.merge(item);
    }

    /// The server refused the first change for good.
    pub fn refused(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }

    /// Takes a item from the server if it is newer than ours.
    pub fn merge(&mut self, item: Item) {
        if self
            .server
            .get(&item.id)
            .is_none_or(|known| known.version < item.version)
        {
            self.server.insert(item.id, item);
        }
    }

    /// Takes a fetched list of changes.
    pub fn fetched(&mut self, response: ItemsResponse) {
        for item in response.items {
            self.merge(item);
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

    fn items(&self) -> Vec<Entry> {
        let mut items: Vec<Entry> = self
            .server
            .values()
            .filter(|c| !c.deleted)
            .map(|c| Entry {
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
                    items.push(Entry {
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

    /// What the screens draw: the items of the current `space` whose name, place
    /// and note contain every word of `query`, by name.
    pub fn view(
        &self,
        space: TaskSpace,
        query: &str,
        texts: &Texts,
        sync: SyncView,
    ) -> InventoryView {
        let mut home: Vec<Entry> = self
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
        InventoryView {
            rows: home.iter().map(|item| row(item, texts)).collect(),
            total,
            saved: self.saved,
            sync,
        }
    }
}

fn row(item: &Entry, texts: &Texts) -> InventoryRow {
    let name = || ("name", Value::Text(item.fields.name.clone()));
    InventoryRow {
        id: target_id(item.target),
        name: item.fields.name.clone(),
        place: item.fields.place.clone(),
        quantity: item.fields.quantity,
        note: item.fields.note.clone(),
        waiting: item.waiting,
        edit_label: texts.format("inventory-edit-named", &[name()]),
        delete_label: texts.format("inventory-delete-named", &[name()]),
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
