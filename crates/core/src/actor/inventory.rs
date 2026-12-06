//! What the actor does for items: keeps them on the device, sends the queued
//! changes one at a time in order, fetches what changed elsewhere, and takes
//! live changes in. Works like the tasks next to it.

use protocol::inventory::{self, Item, ItemFields, ItemsResponse, UpdateItem};
use protocol::task::TaskSpace;
use protocol::{ErrorCode, UserId};

use super::{Actor, Failure, Msg};
use crate::inventory::{Inventory, Request, STORAGE_KEY};
use crate::notice::{Notice, Reason};
use crate::tasks::sync_view;
use crate::view::{ConnectionState, InventoryView};
use i18n::Texts;

/// Whether sending the same thing again later can work.
fn worth_retrying(reason: Reason) -> bool {
    match reason {
        Reason::Unreachable | Reason::Unreadable => true,
        Reason::Status(status) => status >= 500 || status == 408 || status == 429,
        Reason::Code(code) => matches!(code, ErrorCode::RateLimited | ErrorCode::Internal),
    }
}

impl Actor {
    /// Takes up the items kept on this device, which need no connection.
    pub(super) async fn load_items(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(STORAGE_KEY).await {
            // Unreadable, perhaps from a newer build, starts afresh.
            self.inventory = serde_json::from_str(&saved).unwrap_or_default();
        }
    }

    pub(super) async fn save_items(&self) {
        let saved = match serde_json::to_string(&self.inventory) {
            Ok(saved) => saved,
            Err(e) => return tracing::error!(error = %e, "could not encode the items"),
        };
        if let Err(e) = self.deps.storage.set(STORAGE_KEY, &saved).await {
            tracing::warn!(error = %e, "could not save the items");
        }
    }

    pub(super) async fn forget_items(&mut self) {
        self.inventory = Inventory::default();
        self.item_query.clear();
        if let Err(e) = self.deps.storage.remove(STORAGE_KEY).await {
            tracing::warn!(error = %e, "could not forget the items");
        }
    }

    pub(super) fn items_for(&mut self, user: UserId) {
        self.inventory.belong_to(user);
    }

    /// The space new items go into: the one the task screens use.
    fn item_space(&self) -> TaskSpace {
        self.households
            .current()
            .map_or(TaskSpace::Personal, |h| TaskSpace::Household(h.id))
    }

    pub(super) fn items_view(&self, texts: &Texts) -> InventoryView {
        let offline = self.inventory.unreachable
            || matches!(
                self.status,
                ConnectionState::Reconnecting { .. }
                    | ConnectionState::Offline
                    | ConnectionState::UpdateRequired
            );
        self.inventory.view(
            self.item_space(),
            &self.item_query,
            texts,
            sync_view(offline, self.inventory.waiting(), texts),
        )
    }

    pub(super) async fn add_item(&mut self, fields: ItemFields) {
        if self.token.is_none() {
            return;
        }
        let space = self.item_space();
        match self.inventory.add(space, fields) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::ItemNotSaved(refusal.0));
                return;
            }
        }
        self.save_items().await;
        self.sync_items();
    }

    pub(super) async fn edit_item(&mut self, id: &str, fields: ItemFields) {
        let Some(target) = self.inventory.target(id) else {
            return;
        };
        match self.inventory.edit(target, fields) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::ItemNotSaved(refusal.0));
                return;
            }
        }
        self.save_items().await;
        self.sync_items();
    }

    pub(super) async fn delete_item(&mut self, id: &str) {
        let Some(target) = self.inventory.target(id) else {
            return;
        };
        self.inventory.delete(target);
        self.save_items().await;
        self.sync_items();
    }

    /// Starts whatever there is to do for the server: fetch what changed, and
    /// send the next queued change. Failures wait for the next tick.
    pub(super) fn sync_items(&mut self) {
        if self.token.is_none() || self.background {
            return;
        }
        let session = self.session;
        if self.inventory.fetch_due && !self.inventory.fetching {
            self.inventory.fetch_due = false;
            self.inventory.fetching = true;
            let request = self.get(&inventory::items_since_path(self.inventory.since));
            self.call(request, move |result| Msg::ItemsFetched { session, result });
        }
        if self.inventory.sending {
            return;
        }
        let Some(next) = self.inventory.next_request() else {
            return;
        };
        self.inventory.sending = true;
        let request = match next {
            Request::Create(create) => {
                self.post(inventory::ITEMS_PATH, serde_json::to_string(&create), true)
            }
            Request::Update { item, fields } => self.put(
                &inventory::item_path(item),
                serde_json::to_string(&UpdateItem { fields }),
            ),
            Request::Delete { item } => self.delete(&inventory::item_path(item)),
        };
        self.call(request, move |result| Msg::ItemSent { session, result });
    }

    pub(super) async fn item_sent(&mut self, result: Result<Item, Failure>) {
        self.inventory.sending = false;
        self.inventory.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(item) => {
                self.inventory.sent(item);
                self.save_items().await;
                self.sync_items();
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            // Sent again at the next tick; the key and the nature of the
            // changes make that safe.
            Err(Failure::Other(reason)) if worth_retrying(reason) => {}
            Err(Failure::Other(reason)) => {
                self.inventory.refused();
                self.error = Some(Notice::ItemRefused(reason));
                self.save_items().await;
                self.sync_items();
            }
        }
    }

    pub(super) async fn items_fetched(&mut self, result: Result<ItemsResponse, Failure>) {
        self.inventory.fetching = false;
        self.inventory.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(response) => {
                self.inventory.fetched(response);
                self.save_items().await;
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(_)) => self.inventory.fetch_due = true,
        }
    }

    /// The households were listed or changed: forget what belonged to those
    /// left, and fetch the items of those joined.
    pub(super) async fn items_households(&mut self) {
        let ids: Vec<u64> = self
            .households
            .list
            .iter()
            .flatten()
            .map(|h| h.id)
            .collect();
        self.inventory.households_are(&ids);
        self.save_items().await;
        self.sync_items();
    }
}
