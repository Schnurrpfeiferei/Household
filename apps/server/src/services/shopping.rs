//! Shopping lists and their items. Who may see or change one is decided in the
//! store, in the same step as the change.

use crate::protocol::quest::QuestKind;
use crate::protocol::shopping::{
    AddRecipe, AddRecipeResponse, CreateShoppingItem, CreateShoppingList, ItemFields, ShoppingItem,
    ShoppingItemsResponse, ShoppingList, ShoppingListsResponse, ShoppingProblem, tidy_list_name,
};

use super::{HouseholdService, Result, ServiceError};

fn problem(problem: ShoppingProblem) -> ServiceError {
    match problem {
        ShoppingProblem::Name => ServiceError::InvalidShoppingName,
        ShoppingProblem::Amount => ServiceError::InvalidShoppingAmount,
        ShoppingProblem::Unit => ServiceError::InvalidShoppingUnit,
        ShoppingProblem::Shop => ServiceError::InvalidShoppingShop,
    }
}

impl HouseholdService {
    /// Creates a list, or returns the one this key made before.
    pub async fn create_shopping_list(
        &self,
        token: &str,
        mut new: CreateShoppingList,
    ) -> Result<ShoppingList> {
        let user = self.authenticate(token).await?;
        tidy_list_name(&mut new.name).map_err(problem)?;
        Ok(self.store.create_shopping_list(user.id, &new).await?)
    }

    pub async fn rename_shopping_list(
        &self,
        token: &str,
        list: u64,
        mut name: String,
    ) -> Result<ShoppingList> {
        let user = self.authenticate(token).await?;
        tidy_list_name(&mut name).map_err(problem)?;
        Ok(self
            .store
            .rename_shopping_list(user.id, list, &name)
            .await?)
    }

    /// Deletes a list and its items; only who made it or owns its household.
    pub async fn delete_shopping_list(&self, token: &str, list: u64) -> Result<ShoppingList> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_shopping_list(user.id, list).await?)
    }

    pub async fn shopping_lists(&self, token: &str, since: u64) -> Result<ShoppingListsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.shopping_lists_since(user.id, since).await?)
    }

    /// Creates an item, or returns the one this key made before.
    pub async fn create_shopping_item(
        &self,
        token: &str,
        mut new: CreateShoppingItem,
    ) -> Result<ShoppingItem> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        let item = self.store.create_shopping_item(user.id, &new).await?;
        self.quest_event(user.id, QuestKind::ShoppingAdded, item.id)
            .await;
        Ok(item)
    }

    pub async fn update_shopping_item(
        &self,
        token: &str,
        item: u64,
        mut fields: ItemFields,
    ) -> Result<ShoppingItem> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        let updated = self
            .store
            .update_shopping_item(user.id, item, &fields)
            .await?;
        // Ticked into the basket: shopping counts once per item and day.
        if updated.fields.ticked {
            self.quest_event(user.id, QuestKind::ShoppingTicked, updated.id)
                .await;
        }
        Ok(updated)
    }

    pub async fn delete_shopping_item(&self, token: &str, item: u64) -> Result<ShoppingItem> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_shopping_item(user.id, item).await?)
    }

    pub async fn shopping_items(&self, token: &str, since: u64) -> Result<ShoppingItemsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.shopping_items_since(user.id, since).await?)
    }

    /// Puts a recipe's ingredients on a list, merged into open lines.
    pub async fn add_recipe_to_list(
        &self,
        token: &str,
        list: u64,
        request: AddRecipe,
    ) -> Result<AddRecipeResponse> {
        let user = self.authenticate(token).await?;
        if request.servings == Some(0) {
            return Err(ServiceError::BadRequest);
        }
        Ok(self
            .store
            .add_recipe_to_list(user.id, list, &request)
            .await?)
    }
}
