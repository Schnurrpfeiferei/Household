//! Recipes. Who may see or change one is decided in the store.

use crate::import::ai;
use crate::protocol::ai::AiJob;
use crate::protocol::quest::QuestKind;
use crate::protocol::recipe::{
    CompleteRecipe, CreateRecipe, MAX_COMPLETE_MESSAGE_CHARS, Recipe, RecipeAddition, RecipeFields,
    RecipesResponse,
};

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

    /// Counts a cooked recipe towards quests. The recipe has to be one the
    /// person can see and not deleted.
    pub async fn recipe_cooked(&self, token: &str, recipe: u64) -> Result<()> {
        let user = self.authenticate(token).await?;
        let found = self.store.recipe(user.id, recipe).await?;
        if found.deleted {
            return Err(crate::repositories::StoreError::NoSuchRecipe.into());
        }
        self.quest_event(user.id, QuestKind::MealCooked, recipe)
            .await;
        self.report_recipe_cooked(user.id, recipe).await;
        Ok(())
    }

    pub async fn recipes(&self, token: &str, since: u64) -> Result<RecipesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.recipes_since(user.id, since).await?)
    }

    /// The rows an AI would add to a recipe to fill what the message says is
    /// missing (#29). Nothing is saved: the person checks the rows and saves the
    /// recipe the ordinary way. The recipe in the request is the one being
    /// edited, so this works before it is saved. Existing rows are never part
    /// of the answer, and a row already in its section is dropped.
    pub async fn complete_recipe(
        &self,
        token: &str,
        request: CompleteRecipe,
    ) -> Result<RecipeAddition> {
        let user = self.authenticate(token).await?;
        let CompleteRecipe {
            mut recipe,
            message,
            language,
        } = request;
        let message = message.trim().to_owned();
        if message.is_empty() {
            return Err(ServiceError::EmptyMessage);
        }
        if message.chars().count() > MAX_COMPLETE_MESSAGE_CHARS {
            return Err(ServiceError::MessageTooLong);
        }
        recipe.tidy().map_err(ServiceError::InvalidRecipe)?;
        let Some(ai_config) = self.ai_for(AiJob::Parsing).await? else {
            return Err(ServiceError::AiNotSetUp);
        };
        // One question at a time per person, on the same limit as messages.
        if !self.sends.allow(user.id) {
            return Err(ServiceError::RateLimited);
        }
        let proposed = ai::complete_recipe(&ai_config, &recipe, &message, language.as_deref())
            .await
            .map_err(|_| ServiceError::AiFailed)?;
        let (mut merged, added) = recipe.with_addition(proposed);
        // The recipe with the rows must still be one the server accepts.
        merged.tidy().map_err(ServiceError::InvalidRecipe)?;
        Ok(added)
    }
}
