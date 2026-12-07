//! Recipes. Who may see or change one is decided in the store.

use crate::protocol::quest::QuestKind;
use crate::protocol::recipe::{CreateRecipe, Recipe, RecipeFields, RecipesResponse};

use super::{HouseholdService, Result, ServiceError, now_ms};

impl HouseholdService {
    pub async fn create_recipe(&self, token: &str, mut new: CreateRecipe) -> Result<Recipe> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(ServiceError::InvalidRecipe)?;
        let recipe = self.store.create_recipe(user.id, &new, now_ms()).await?;
        self.quest_event(user.id, QuestKind::RecipeSaved, recipe.id)
            .await;
        Ok(recipe)
    }

    pub async fn update_recipe(
        &self,
        token: &str,
        recipe: u64,
        mut fields: RecipeFields,
    ) -> Result<Recipe> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(ServiceError::InvalidRecipe)?;
        Ok(self.store.update_recipe(user.id, recipe, &fields).await?)
    }

    pub async fn delete_recipe(&self, token: &str, recipe: u64) -> Result<Recipe> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_recipe(user.id, recipe).await?)
    }

    pub async fn recipes(&self, token: &str, since: u64) -> Result<RecipesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.recipes_since(user.id, since).await?)
    }
}
