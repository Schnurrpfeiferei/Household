//! Inventory items. Who may see or change one is decided in the store, in the
//! same step as the change.

use crate::protocol::inventory::{CreateItem, Item, ItemFields, ItemProblem, ItemsResponse};

use super::{HouseholdService, Result, ServiceError};

fn tidy(fields: &mut ItemFields) -> Result<()> {
    fields.tidy().map_err(|problem| match problem {
        ItemProblem::Name => ServiceError::InvalidItemName,
        ItemProblem::TooLong => ServiceError::ItemFieldTooLong,
        ItemProblem::Quantity => ServiceError::InvalidItemQuantity,
    })
}

impl HouseholdService {
    /// Creates an item, or returns the one this key made before.
    pub async fn create_item(&self, token: &str, mut new: CreateItem) -> Result<Item> {
        let user = self.authenticate(token).await?;
        tidy(&mut new.fields)?;
        let change = self.store.create_item(user.id, &new).await?;
        Ok(change.item)
    }

    /// Replaces what is written about an item.
    pub async fn update_item(
        &self,
        token: &str,
        item: u64,
        mut fields: ItemFields,
    ) -> Result<Item> {
        let user = self.authenticate(token).await?;
        tidy(&mut fields)?;
        let change = self.store.update_item(user.id, item, &fields).await?;
        Ok(change.item)
    }

    /// Deletes an item.
    pub async fn delete_item(&self, token: &str, item: u64) -> Result<Item> {
        let user = self.authenticate(token).await?;
        let change = self.store.delete_item(user.id, item).await?;
        Ok(change.item)
    }

    /// The items the caller can see that changed after `since`.
    pub async fn items(&self, token: &str, since: u64) -> Result<ItemsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.items_since(user.id, since).await?)
    }
}
