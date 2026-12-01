//! Contacts. Who may see or change one is decided in the store, in the same
//! step as the change.

use std::sync::Arc;

use protocol::contact::{Contact, ContactFields, ContactProblem, ContactsResponse, CreateContact};

use super::{ContactEvent, HouseholdService, Result, ServiceError};
use crate::ContactChange;

fn tidy(fields: &mut ContactFields) -> Result<()> {
    fields.tidy().map_err(|problem| match problem {
        ContactProblem::Name => ServiceError::InvalidContactName,
        ContactProblem::TooLong => ServiceError::ContactFieldTooLong,
        ContactProblem::Phone => ServiceError::InvalidContactPhone,
        ContactProblem::Email => ServiceError::InvalidContactEmail,
    })
}

impl HouseholdService {
    /// Creates a contact, or returns the one this key made before.
    pub async fn create_contact(&self, token: &str, mut new: CreateContact) -> Result<Contact> {
        let user = self.authenticate(token).await?;
        tidy(&mut new.fields)?;
        let change = self.inner.store.create_contact(user.id, &new).await?;
        Ok(self.announce_contact(change))
    }

    /// Replaces what is written about a contact.
    pub async fn update_contact(
        &self,
        token: &str,
        contact: u64,
        mut fields: ContactFields,
    ) -> Result<Contact> {
        let user = self.authenticate(token).await?;
        tidy(&mut fields)?;
        let change = self
            .inner
            .store
            .update_contact(user.id, contact, &fields)
            .await?;
        Ok(self.announce_contact(change))
    }

    /// Deletes a contact.
    pub async fn delete_contact(&self, token: &str, contact: u64) -> Result<Contact> {
        let user = self.authenticate(token).await?;
        let change = self.inner.store.delete_contact(user.id, contact).await?;
        Ok(self.announce_contact(change))
    }

    /// The contacts the caller can see that changed after `since`.
    pub async fn contacts(&self, token: &str, since: u64) -> Result<ContactsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.contacts_since(user.id, since).await?)
    }

    /// Tells everyone who can see the contact, if it changed.
    fn announce_contact(&self, change: ContactChange) -> Contact {
        if change.changed {
            // Fails only when nobody is connected.
            let _ = self.inner.contact_events.send(Arc::new(ContactEvent {
                contact: change.contact.clone(),
                audience: change.audience,
            }));
        }
        change.contact
    }
}
