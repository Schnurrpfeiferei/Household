//! What the actor does for contacts: keeps them on the device, sends the queued
//! changes one at a time in order, fetches what changed elsewhere, and takes
//! live changes in. Works like the tasks next to it.

use protocol::contact::{self, Contact, ContactFields, ContactsResponse, UpdateContact};
use protocol::task::TaskSpace;
use protocol::{ErrorCode, UserId};

use super::{Actor, Failure, Msg};
use crate::contacts::{Contacts, Request, STORAGE_KEY};
use crate::notice::{Notice, Reason};
use crate::tasks::sync_view;
use crate::view::{ConnectionState, ContactsView};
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
    /// Takes up the contacts kept on this device, which need no connection.
    pub(super) async fn load_contacts(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(STORAGE_KEY).await {
            // Unreadable, perhaps from a newer build, starts afresh.
            self.contacts = serde_json::from_str(&saved).unwrap_or_default();
        }
    }

    pub(super) async fn save_contacts(&self) {
        let saved = match serde_json::to_string(&self.contacts) {
            Ok(saved) => saved,
            Err(e) => return tracing::error!(error = %e, "could not encode the contacts"),
        };
        if let Err(e) = self.deps.storage.set(STORAGE_KEY, &saved).await {
            tracing::warn!(error = %e, "could not save the contacts");
        }
    }

    pub(super) async fn forget_contacts(&mut self) {
        self.contacts = Contacts::default();
        self.contact_query.clear();
        if let Err(e) = self.deps.storage.remove(STORAGE_KEY).await {
            tracing::warn!(error = %e, "could not forget the contacts");
        }
    }

    pub(super) fn contacts_for(&mut self, user: UserId) {
        self.contacts.belong_to(user);
    }

    /// The space new contacts go into: the one the task screens use.
    fn contact_space(&self) -> TaskSpace {
        self.households
            .current()
            .map_or(TaskSpace::Personal, |h| TaskSpace::Household(h.id))
    }

    pub(super) fn contacts_view(&self, texts: &Texts) -> ContactsView {
        let offline = self.contacts.unreachable
            || matches!(
                self.status,
                ConnectionState::Reconnecting { .. }
                    | ConnectionState::Offline
                    | ConnectionState::UpdateRequired
            );
        self.contacts.view(
            self.contact_space(),
            &self.contact_query,
            texts,
            sync_view(offline, self.contacts.waiting(), texts),
        )
    }

    pub(super) async fn add_contact(&mut self, fields: ContactFields) {
        if self.token.is_none() {
            return;
        }
        let space = self.contact_space();
        match self.contacts.add(space, fields) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::ContactNotSaved(refusal.0));
                return;
            }
        }
        self.save_contacts().await;
        self.sync_contacts();
    }

    pub(super) async fn edit_contact(&mut self, id: &str, fields: ContactFields) {
        let Some(target) = self.contacts.target(id) else {
            return;
        };
        match self.contacts.edit(target, fields) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::ContactNotSaved(refusal.0));
                return;
            }
        }
        self.save_contacts().await;
        self.sync_contacts();
    }

    pub(super) async fn delete_contact(&mut self, id: &str) {
        let Some(target) = self.contacts.target(id) else {
            return;
        };
        self.contacts.delete(target);
        self.save_contacts().await;
        self.sync_contacts();
    }

    /// Starts whatever there is to do for the server: fetch what changed, and
    /// send the next queued change. Failures wait for the next tick.
    pub(super) fn sync_contacts(&mut self) {
        if self.token.is_none() || self.background {
            return;
        }
        let session = self.session;
        if self.contacts.fetch_due && !self.contacts.fetching {
            self.contacts.fetch_due = false;
            self.contacts.fetching = true;
            let request = self.get(&contact::contacts_since_path(self.contacts.since));
            self.call(request, move |result| Msg::ContactsFetched {
                session,
                result,
            });
        }
        if self.contacts.sending {
            return;
        }
        let Some(next) = self.contacts.next_request() else {
            return;
        };
        self.contacts.sending = true;
        let request = match next {
            Request::Create(create) => {
                self.post(contact::CONTACTS_PATH, serde_json::to_string(&create), true)
            }
            Request::Update { contact, fields } => self.put(
                &contact::contact_path(contact),
                serde_json::to_string(&UpdateContact { fields }),
            ),
            Request::Delete { contact } => self.delete(&contact::contact_path(contact)),
        };
        self.call(request, move |result| Msg::ContactSent { session, result });
    }

    pub(super) async fn contact_sent(&mut self, result: Result<Contact, Failure>) {
        self.contacts.sending = false;
        self.contacts.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(contact) => {
                self.contacts.sent(contact);
                self.save_contacts().await;
                self.sync_contacts();
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            // Sent again at the next tick; the key and the nature of the
            // changes make that safe.
            Err(Failure::Other(reason)) if worth_retrying(reason) => {}
            Err(Failure::Other(reason)) => {
                self.contacts.refused();
                self.error = Some(Notice::ContactRefused(reason));
                self.save_contacts().await;
                self.sync_contacts();
            }
        }
    }

    pub(super) async fn contacts_fetched(&mut self, result: Result<ContactsResponse, Failure>) {
        self.contacts.fetching = false;
        self.contacts.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(response) => {
                self.contacts.fetched(response);
                self.save_contacts().await;
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(_)) => self.contacts.fetch_due = true,
        }
    }

    /// A contact changed elsewhere, or here on another device.
    pub(super) async fn contact_changed(&mut self, contact: Contact) {
        self.contacts.merge(contact);
        self.save_contacts().await;
    }

    /// The households were listed or changed: forget what belonged to those
    /// left, and fetch the contacts of those joined.
    pub(super) async fn contacts_households(&mut self) {
        let ids: Vec<u64> = self
            .households
            .list
            .iter()
            .flatten()
            .map(|h| h.id)
            .collect();
        self.contacts.households_are(&ids);
        self.save_contacts().await;
        self.sync_contacts();
    }
}
