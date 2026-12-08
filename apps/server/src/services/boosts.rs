//! Boost items: the inventory, a preview of a use and the use itself. The server
//! owns what a use does; a request names an item and a creature and nothing
//! else.

use crate::protocol::UserId;
use crate::protocol::boost::{
    BoostItem, BoostResult, BoostsResponse, MAX_REQUEST_ID, UseBoostRequest,
};
use crate::protocol::quest::Creature;
use crate::quests::{BoostDef, CATALOG, STAT_BONUS_CAP, apply_boost, experience_to_next};
use crate::repositories::StoreError;

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    /// The boost items the person has.
    pub async fn boosts(&self, token: &str) -> Result<BoostsResponse> {
        let user = self.authenticate(token).await?;
        let owned = self.store.owned_boosts(user.id).await?;
        // What the catalog no longer has cannot be used, so it is not listed.
        let items = owned
            .into_iter()
            .filter_map(|o| {
                let def = CATALOG.boost(&o.key)?;
                Some(BoostItem {
                    key: def.key.to_owned(),
                    kind: def.kind.as_str().to_owned(),
                    rarity: def.rarity,
                    season: def.season.map(str::to_owned),
                    count: o.count,
                    value: def.value,
                    stat: def.stat.map(|s| s.as_str().to_owned()),
                })
            })
            .collect();
        Ok(BoostsResponse {
            items,
            stat_bonus_cap: STAT_BONUS_CAP,
        })
    }

    /// What using the item on the creature would do. Nothing changes.
    pub async fn preview_boost(
        &self,
        token: &str,
        request: UseBoostRequest,
    ) -> Result<BoostResult> {
        let user = self.authenticate(token).await?;
        let def = checked(&request)?;
        let creature = self.owned_creature(user.id, &request.species).await?;
        let count = self.store.boost_count(user.id, def.key).await?;
        if count == 0 {
            return Err(StoreError::NoSuchBoost.into());
        }
        let effect = apply_boost(def, creature.level, creature.experience, creature.bonus);
        let after = after_effect(creature.clone(), &effect);
        Ok(BoostResult {
            item: def.key.to_owned(),
            species: request.species,
            used: false,
            blocked: effect.blocked.map(|b| b.as_str().to_owned()),
            experience_gained: effect.experience_gained,
            level_before: creature.level,
            level: effect.level,
            leveled_up: effect.level > creature.level,
            stat: def
                .stat
                .filter(|_| effect.stat_gained > 0)
                .map(|s| s.as_str().to_owned()),
            stat_gained: effect.stat_gained,
            creature: after,
            count,
        })
    }

    /// Uses one item on a creature, once per request id.
    pub async fn use_boost(&self, token: &str, request: UseBoostRequest) -> Result<BoostResult> {
        let user = self.authenticate(token).await?;
        let def = checked(&request)?;
        let used = self
            .store
            .use_boost(user.id, &request.request_id, def, &request.species)
            .await?;
        let creature = self.owned_creature(user.id, &used.species).await?;
        let count = self.store.boost_count(user.id, &used.item).await?;
        Ok(BoostResult {
            leveled_up: used.level > used.level_before,
            item: used.item,
            species: used.species,
            used: used.used,
            blocked: used.blocked,
            experience_gained: used.experience_gained,
            level_before: used.level_before,
            level: used.level,
            stat: used.stat,
            stat_gained: used.stat_gained,
            creature,
            count,
        })
    }

    /// A creature the person owns, as the collection shows it.
    async fn owned_creature(&self, user: UserId, species: &str) -> Result<Creature> {
        self.creatures_of(user)
            .await?
            .into_iter()
            .find(|c| c.species == species && c.count > 0)
            .ok_or_else(|| StoreError::NoSuchCreature.into())
    }
}

/// The catalog entry of the item a request names, once the request id is fine.
/// An item the catalog does not have is one nobody can have.
fn checked(request: &UseBoostRequest) -> Result<&'static BoostDef> {
    if request.request_id.is_empty() || request.request_id.chars().count() > MAX_REQUEST_ID {
        return Err(ServiceError::BadRequest);
    }
    CATALOG
        .boost(&request.item)
        .ok_or_else(|| StoreError::NoSuchBoost.into())
}

/// `creature` as it would be after `effect`.
fn after_effect(mut creature: Creature, effect: &crate::quests::BoostEffect) -> Creature {
    if let Some(def) = CATALOG.creature(&creature.species) {
        creature.level = effect.level;
        creature.experience = effect.experience;
        creature.next_level_experience = experience_to_next(effect.level);
        creature.bonus = effect.bonus;
        creature.stats = def.stats_at(effect.level).plus(effect.bonus);
    }
    creature
}
