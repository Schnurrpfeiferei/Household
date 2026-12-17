//! Global events, the ghost raid and the recipe exchange from the instance's
//! side (#286). Rewards the Hub grants are given here; a copied recipe
//! remembers where it came from, so cooking it tells the Hub.

use crate::protocol::UserId;
use crate::protocol::hub::{
    Arena, EVENT_CLAIM, EVENTS, EventRef, Events, PlayerRef, RAID, RAID_ATTACK, RAID_CLAIM,
    RECIPE_COOKED, RECIPE_GET, RECIPE_SHARE, RECIPES, RaidHit, RaidRef, RaidView, RecipeSearch,
    Reward, ShareRecipe, SharedRecipe, SharedRecipeRef, SharedRecipeSummary, SharedRecipes, TEAM,
};
use crate::protocol::online::{CopyRecipe, ShareRecipeRequest};
use crate::protocol::recipe::{CreateRecipe, Recipe};

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    pub async fn online_events(&self, token: &str) -> Result<Events> {
        let user = self.authenticate(token).await?;
        let person = self.online_person_of(user.id).await?;
        self.report_own(&person).await;
        self.hub_send(EVENTS, &PlayerRef { player: user.id.0 })
            .await
    }

    pub async fn claim_online_event(&self, token: &str, event: u64) -> Result<Reward> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let reward: Reward = self
            .hub_send(
                EVENT_CLAIM,
                &EventRef {
                    player: user.id.0,
                    event,
                },
            )
            .await?;
        self.give_reward(user.id, &reward).await?;
        Ok(reward)
    }

    pub async fn online_raid(&self, token: &str) -> Result<RaidView> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(RAID, &PlayerRef { player: user.id.0 }).await
    }

    /// Fights the raid boss with the saved team, sent again first so the Hub
    /// fights with today's levels.
    pub async fn attack_online_raid(&self, token: &str) -> Result<RaidHit> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let species = self.store.online_team(user.id).await?;
        if species.is_empty() {
            return Err(ServiceError::BadRequest);
        }
        let snapshot = self.snapshot(user.id, &species).await?;
        self.hub_send::<_, Arena>(TEAM, &snapshot).await?;
        self.hub_send(RAID_ATTACK, &PlayerRef { player: user.id.0 })
            .await
    }

    pub async fn claim_online_raid(&self, token: &str, raid: u64) -> Result<Reward> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let reward: Reward = self
            .hub_send(
                RAID_CLAIM,
                &RaidRef {
                    player: user.id.0,
                    raid,
                },
            )
            .await?;
        self.give_reward(user.id, &reward).await?;
        Ok(reward)
    }

    pub async fn online_recipes(
        &self,
        token: &str,
        search: Option<String>,
    ) -> Result<SharedRecipes> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            RECIPES,
            &RecipeSearch {
                player: user.id.0,
                search,
            },
        )
        .await
    }

    /// Shares one of the person's recipes under their public name.
    pub async fn share_online_recipe(
        &self,
        token: &str,
        request: ShareRecipeRequest,
    ) -> Result<SharedRecipeSummary> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let recipe = self.store.recipe(user.id, request.recipe).await?;
        if recipe.deleted {
            return Err(crate::repositories::StoreError::NoSuchRecipe.into());
        }
        self.hub_send(
            RECIPE_SHARE,
            &ShareRecipe {
                player: user.id.0,
                recipe: recipe.fields,
            },
        )
        .await
    }

    pub async fn online_recipe(&self, token: &str, recipe: u64) -> Result<SharedRecipe> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            RECIPE_GET,
            &SharedRecipeRef {
                player: user.id.0,
                recipe,
            },
        )
        .await
    }

    /// Saves a copy of a shared recipe among the person's own.
    pub async fn copy_online_recipe(
        &self,
        token: &str,
        recipe: u64,
        request: CopyRecipe,
    ) -> Result<Recipe> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let shared: SharedRecipe = self
            .hub_send(
                RECIPE_GET,
                &SharedRecipeRef {
                    player: user.id.0,
                    recipe,
                },
            )
            .await?;
        let copy = self
            .create_recipe(
                token,
                CreateRecipe {
                    key: request.key,
                    space: request.space,
                    fields: shared.recipe,
                },
            )
            .await?;
        self.store
            .save_recipe_copy(user.id, copy.id, recipe)
            .await?;
        Ok(copy)
    }

    /// Tells the Hub that a copy of a shared recipe was cooked. Offline, or
    /// for a recipe of the person's own, nothing happens.
    pub(super) async fn report_recipe_cooked(&self, user: UserId, recipe: u64) {
        let result = async {
            let Some(shared) = self.store.recipe_copy_of(user, recipe).await? else {
                return Ok(());
            };
            if self.store.online_person(user).await?.is_none() {
                return Ok(());
            }
            self.hub_send::<_, serde_json::Value>(
                RECIPE_COOKED,
                &SharedRecipeRef {
                    player: user.0,
                    recipe: shared,
                },
            )
            .await
            .map(|_| ())
        }
        .await;
        if let Err(error) = result {
            tracing::info!(%error, "could not tell the Hub a shared recipe was cooked");
        }
    }
}
