//! Global events, the ghost raid and the recipe exchange at the Hub (#286).
//!
//! An event counts the weekly numbers people share, so it is as unverified
//! as those boards. A raid hit is fought by the Hub from the saved team, so
//! its damage is verified. A shared recipe is checked like any recipe.

use crate::hub::raid::{boss, check_event, check_raid, hit};
use crate::hub::season::{POINTS_EVENT, POINTS_RAID_HIT, POINTS_RECIPE_COOKED};
use crate::protocol::hub::{
    EVENT_CLAIM, EVENTS, EventRef, Events, GlobalEvent, NewEvent, NewRaid, PlayerRef, RAID,
    RAID_ATTACK, RAID_CLAIM, RECIPE_COOKED, RECIPE_GET, RECIPE_LIST_SIZE, RECIPE_SHARE, RECIPES,
    RECIPES_PER_DAY, Raid, RaidHit, RaidRef, RaidView, Raids, RecipeSearch, ShareRecipe,
    SharedRecipe, SharedRecipeRef, SharedRecipes,
};
use crate::repositories::{StoredEvent, StoredRaid};

use super::hub::{HubCaller, answer, parse};
use super::hub_pvp::seed;
use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// How long an ended event or raid is still listed, to claim its reward.
const CLAIM_DAYS: i64 = 14;

/// The day `days` before `day`, both `YYYY-MM-DD`.
fn days_before(day: &str, days: i64) -> String {
    day.parse::<jiff::civil::Date>()
        .ok()
        .and_then(|d| d.checked_sub(jiff::Span::new().days(days)).ok())
        .map(|d| d.to_string())
        .unwrap_or_default()
}

impl HouseholdService {
    pub(super) async fn hub_world_call(
        &self,
        caller: &HubCaller,
        method: &str,
        body: &[u8],
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(match method {
            EVENTS => {
                let request: PlayerRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let since = days_before(&today(), CLAIM_DAYS);
                let mut events = Vec::new();
                for event in self.store.hub_events(&since).await? {
                    events.push(self.event_view(event, me.id).await?);
                }
                answer(&Events { events })?
            }
            EVENT_CLAIM => {
                let request: EventRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let event = self
                    .store
                    .hub_event(request.event)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                let view = self.event_view(event, me.id).await?;
                if view.progress < view.goal || view.yours == 0 {
                    return Err(ServiceError::BadRequest);
                }
                if !self.store.hub_claim_event(view.id, me.id).await? {
                    return Err(ServiceError::AlreadyClaimed);
                }
                self.hub_award(me.id, "event", &view.id.to_string(), POINTS_EVENT)
                    .await;
                answer(&view.reward)?
            }
            RAID => {
                let request: PlayerRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let day = today();
                let raid = match self
                    .store
                    .hub_current_raid(&day, &days_before(&day, CLAIM_DAYS))
                    .await?
                {
                    Some(raid) => Some(self.raid_view(raid, me.id).await?),
                    None => None,
                };
                answer(&RaidView { raid })?
            }
            RAID_ATTACK => {
                let request: PlayerRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_raid_attack(me.id).await?)?
            }
            RAID_CLAIM => {
                let request: RaidRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let raid = self
                    .store
                    .hub_raid(request.raid)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                let view = self.raid_view(raid, me.id).await?;
                if view.remaining > 0 || view.your_damage == 0 {
                    return Err(ServiceError::BadRequest);
                }
                if !self.store.hub_claim_raid(view.id, me.id).await? {
                    return Err(ServiceError::AlreadyClaimed);
                }
                answer(&view.reward)?
            }
            RECIPE_SHARE => {
                let mut request: ShareRecipe = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                request.recipe.tidy().map_err(ServiceError::InvalidRecipe)?;
                if self.store.hub_recipes_shared_today(me.id).await? >= RECIPES_PER_DAY {
                    return Err(ServiceError::DailyLimit);
                }
                let id = self.store.hub_share_recipe(me.id, &request.recipe).await?;
                let (summary, _, _) = self
                    .store
                    .hub_recipe(id, me.id)
                    .await?
                    .ok_or(ServiceError::Internal)?;
                answer(&summary)?
            }
            RECIPES => {
                let request: RecipeSearch = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let search = request
                    .search
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.chars().take(80).collect::<String>());
                let recipes = self
                    .store
                    .hub_recipes(search.as_deref(), me.id, RECIPE_LIST_SIZE)
                    .await?;
                answer(&SharedRecipes { recipes })?
            }
            RECIPE_GET => {
                let request: SharedRecipeRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let (summary, recipe, _) = self
                    .store
                    .hub_recipe(request.recipe, me.id)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                answer(&SharedRecipe { summary, recipe })?
            }
            RECIPE_COOKED => {
                let request: SharedRecipeRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let (_, _, author) = self
                    .store
                    .hub_recipe(request.recipe, me.id)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                // Cooking one's own recipe counts for nothing.
                if author != me.id && self.store.hub_cook_recipe(request.recipe, me.id).await? {
                    self.hub_award(
                        author,
                        "cooked",
                        &format!("{}:{}", request.recipe, me.id),
                        POINTS_RECIPE_COOKED,
                    )
                    .await;
                }
                answer(&serde_json::json!({}))?
            }
            _ => return Ok(None),
        }))
    }

    async fn event_view(&self, event: StoredEvent, player: u64) -> Result<GlobalEvent> {
        let (progress, yours) = self.store.hub_event_progress(&event, player).await?;
        let claimed = self.store.hub_event_claimed(event.id, player).await?;
        Ok(GlobalEvent {
            id: event.id,
            title: event.title,
            metric: event.metric,
            goal: event.goal,
            starts_on: event.starts_on,
            ends_on: event.ends_on,
            progress,
            yours,
            reward: event.reward,
            claimed,
        })
    }

    async fn raid_view(&self, raid: StoredRaid, player: u64) -> Result<Raid> {
        let (your_damage, hit_today, claimed) = self
            .store
            .hub_raid_player(raid.id, player, &today())
            .await?;
        Ok(Raid {
            id: raid.id,
            title: raid.title,
            species: raid.species,
            level: raid.level,
            health: raid.health,
            remaining: raid.remaining,
            starts_on: raid.starts_on,
            ends_on: raid.ends_on,
            reward: raid.reward,
            your_damage,
            hit_today,
            claimed,
        })
    }

    /// The saved team fights the boss once; its damage comes off the pool.
    async fn hub_raid_attack(&self, player: u64) -> Result<RaidHit> {
        let day = today();
        let raid = self
            .store
            .hub_current_raid(&day, &day)
            .await?
            .filter(|r| r.remaining > 0)
            .ok_or(ServiceError::NotFound)?;
        let team = self
            .store
            .hub_team(player)
            .await?
            .ok_or(ServiceError::BadRequest)?;
        let you = crate::hub::pvp::fighters(&team.team);
        let foe = vec![boss(&raid.species, raid.level).ok_or(ServiceError::Internal)?];
        let (damage, events) = hit(you.clone(), foe[0].clone(), seed());
        let dealt = self
            .store
            .hub_raid_hit(raid.id, player, &day, damage)
            .await?
            .ok_or(ServiceError::DailyLimit)?;
        self.hub_award(
            player,
            "raid",
            &format!("{}:{day}", raid.id),
            POINTS_RAID_HIT,
        )
        .await;
        let raid = self
            .store
            .hub_raid(raid.id)
            .await?
            .ok_or(ServiceError::Internal)?;
        Ok(RaidHit {
            damage: dealt,
            you,
            foe,
            events,
            raid: self.raid_view(raid, player).await?,
        })
    }

    fn require_hub(&self) -> Result<()> {
        if self.config.hub.enabled {
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Every event, for the Hub admin.
    pub async fn hub_admin_events(&self, token: &str) -> Result<Events> {
        self.require_admin(token).await?;
        self.require_hub()?;
        let mut events = Vec::new();
        for event in self.store.hub_events("").await? {
            events.push(self.event_view(event, 0).await?);
        }
        Ok(Events { events })
    }

    pub async fn hub_create_event(&self, token: &str, new: NewEvent) -> Result<GlobalEvent> {
        self.require_admin(token).await?;
        self.require_hub()?;
        let ends_on = check_event(&new, &today()).map_err(|_| ServiceError::InvalidSetting)?;
        let id = self.store.hub_create_event(&new, &ends_on).await?;
        let event = self
            .store
            .hub_event(id)
            .await?
            .ok_or(ServiceError::Internal)?;
        self.event_view(event, 0).await
    }

    /// Every raid, for the Hub admin.
    pub async fn hub_admin_raids(&self, token: &str) -> Result<Raids> {
        self.require_admin(token).await?;
        self.require_hub()?;
        let mut raids = Vec::new();
        for raid in self.store.hub_raids().await? {
            raids.push(self.raid_view(raid, 0).await?);
        }
        Ok(Raids { raids })
    }

    /// Starts a raid today. Only one raid runs at a time.
    pub async fn hub_create_raid(&self, token: &str, new: NewRaid) -> Result<Raid> {
        self.require_admin(token).await?;
        self.require_hub()?;
        let day = today();
        check_raid(&new, &day).map_err(|_| ServiceError::InvalidSetting)?;
        if self
            .store
            .hub_current_raid(&day, &day)
            .await?
            .is_some_and(|r| r.remaining > 0)
        {
            return Err(ServiceError::InvalidSetting);
        }
        let id = self.store.hub_create_raid(&new, &day).await?;
        let raid = self
            .store
            .hub_raid(id)
            .await?
            .ok_or(ServiceError::Internal)?;
        self.raid_view(raid, 0).await
    }

    /// The damage board of the current raid.
    pub(super) async fn hub_raid_rows(
        &self,
        instance: Option<u64>,
    ) -> Result<Vec<crate::repositories::BoardRow>> {
        let day = today();
        match self
            .store
            .hub_current_raid(&day, &days_before(&day, CLAIM_DAYS))
            .await?
        {
            Some(raid) => self.store.hub_raid_board(raid.id, instance).await,
            None => Ok(Vec::new()),
        }
        .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_before_crosses_months() {
        assert_eq!(days_before("2027-03-03", 14), "2027-02-17");
    }
}
