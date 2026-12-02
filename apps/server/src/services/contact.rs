//! Contacts. Who may see or change one is decided in the store, in the same
//! step as the change.

use protocol::contact::{Contact, ContactFields, ContactProblem, ContactsResponse, CreateContact};

use super::{HouseholdService, Result, ServiceError};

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
        let change = self.store.create_contact(user.id, &new).await?;
        Ok(change.contact)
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
            .store
            .update_contact(user.id, contact, &fields)
            .await?;
        Ok(change.contact)
    }

    /// Deletes a contact.
    pub async fn delete_contact(&self, token: &str, contact: u64) -> Result<Contact> {
        let user = self.authenticate(token).await?;
        let change = self.store.delete_contact(user.id, contact).await?;
        Ok(change.contact)
    }

    /// The contacts the caller can see that changed after `since`.
    pub async fn contacts(&self, token: &str, since: u64) -> Result<ContactsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.contacts_since(user.id, since).await?)
    }

}
