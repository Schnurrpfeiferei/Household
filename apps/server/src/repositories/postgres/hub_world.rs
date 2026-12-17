//! Storage of global events, the ghost raid and the recipe exchange at the
//! Hub (#286), and of an instance's copies of shared recipes.

use super::hub_pvp::{BoardRow, RANKED_INSTANCE, board_rows};
use super::*;
use crate::protocol::hub::{
    EventMetric, NewEvent, NewRaid, Reward, RewardKind, SharedRecipeSummary,
};
use crate::protocol::recipe::RecipeFields;

/// An event as stored, without the counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    pub id: u64,
    pub title: String,
    pub metric: EventMetric,
    pub goal: u64,
    pub starts_on: String,
    pub ends_on: String,
    pub reward: Reward,
}

/// A raid as stored, without what one player did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRaid {
    pub id: u64,
    pub title: String,
    pub species: String,
    pub level: u32,
    pub health: u64,
    pub remaining: u64,
    pub starts_on: String,
    pub ends_on: String,
    pub reward: Reward,
}

fn reward(text: &str) -> Reward {
    serde_json::from_str(text).unwrap_or(Reward {
        kind: RewardKind::Chest,
        key: String::new(),
    })
}

fn json<T: serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| StoreError::Backend(e.to_string()))
}

fn big(row: &PgRow, name: &str) -> Result<u64> {
    let value: i64 = row.try_get(name)?;
    Ok(u64::try_from(value).unwrap_or_default())
}

const EVENT_COLUMNS: &str = "id, title, metric, goal, starts_on, ends_on, reward";

fn event(row: &PgRow) -> Result<StoredEvent> {
    let metric: String = row.try_get("metric")?;
    let text: String = row.try_get("reward")?;
    Ok(StoredEvent {
        id: from_db(row.try_get("id")?),
        title: row.try_get("title")?,
        metric: EventMetric::parse(&metric).unwrap_or(EventMetric::TasksDone),
        goal: big(row, "goal")?,
        starts_on: row.try_get("starts_on")?,
        ends_on: row.try_get("ends_on")?,
        reward: reward(&text),
    })
}

const RAID_COLUMNS: &str =
    "id, title, species, level, health, remaining, starts_on, ends_on, reward";

fn raid(row: &PgRow) -> Result<StoredRaid> {
    let level: i32 = row.try_get("level")?;
    let text: String = row.try_get("reward")?;
    Ok(StoredRaid {
        id: from_db(row.try_get("id")?),
        title: row.try_get("title")?,
        species: row.try_get("species")?,
        level: u32::try_from(level).unwrap_or(1),
        health: big(row, "health")?,
        remaining: big(row, "remaining")?,
        starts_on: row.try_get("starts_on")?,
        ends_on: row.try_get("ends_on")?,
        reward: reward(&text),
    })
}

const RECIPE_COLUMNS: &str = "r.id, r.title, r.tags, r.cooks, r.player_id, p.name AS author,
    i.name AS instance, (extract(epoch FROM r.at) * 1000)::bigint AS at_ms";

fn recipe_summary(row: &PgRow, player: u64) -> Result<SharedRecipeSummary> {
    let tags: String = row.try_get("tags")?;
    let cooks: i32 = row.try_get("cooks")?;
    let author: u64 = from_db(row.try_get("player_id")?);
    Ok(SharedRecipeSummary {
        id: from_db(row.try_get("id")?),
        title: row.try_get("title")?,
        tags: serde_json::from_str(&tags).unwrap_or_default(),
        author: row.try_get("author")?,
        instance: row.try_get("instance")?,
        cooks: u32::try_from(cooks).unwrap_or_default(),
        mine: author == player,
        at_ms: from_db(row.try_get("at_ms")?),
    })
}

impl Repository {
    pub async fn hub_create_event(&self, new: &NewEvent, ends_on: &str) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_events (title, metric, goal, starts_on, ends_on, reward)
                 VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
            )
            .bind(new.title.trim())
            .bind(new.metric.as_str())
            .bind(to_db(new.goal))
            .bind(&new.starts_on)
            .bind(ends_on)
            .bind(json(&new.reward)?)
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    /// Events that end on `since` or later, by start.
    pub async fn hub_events(&self, since: &str) -> Result<Vec<StoredEvent>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {EVENT_COLUMNS} FROM hub_events WHERE ends_on >= $1
                 ORDER BY starts_on, id"
            )))
            .bind(since)
            .fetch_all()
            .await?;
        rows.iter().map(event).collect()
    }

    pub async fn hub_event(&self, id: u64) -> Result<Option<StoredEvent>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {EVENT_COLUMNS} FROM hub_events WHERE id = $1"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        row.as_ref().map(event).transpose()
    }

    /// What everyone and what `player` added to an event: the weeks people
    /// shared, of instances that are not banned.
    pub async fn hub_event_progress(&self, event: &StoredEvent, player: u64) -> Result<(u64, u64)> {
        let column = match event.metric {
            EventMetric::TasksDone => "s.tasks_done",
            EventMetric::MealsCooked => "s.meals_cooked",
            EventMetric::QuestsDone => "(s.daily_quests + s.weekly_quests)",
        };
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT coalesce(sum({column}), 0)::bigint AS total,
                        coalesce(sum({column}) FILTER (WHERE p.id = $3), 0)::bigint AS yours
                 FROM hub_stats s JOIN hub_players p ON p.id = s.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE s.week BETWEEN $1 AND $2 AND p.share_stats AND i.banned_at IS NULL"
            )))
            .bind(&event.starts_on)
            .bind(&event.ends_on)
            .bind(to_db(player))
            .fetch_one()
            .await?;
        Ok((big(&row, "total")?, big(&row, "yours")?))
    }

    pub async fn hub_event_claimed(&self, event: u64, player: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT 1 FROM hub_event_claims WHERE event_id = $1 AND player_id = $2")
            .bind(to_db(event))
            .bind(to_db(player))
            .fetch_optional()
            .await?;
        Ok(row.is_some())
    }

    /// Records a claim; false when it was claimed before.
    pub async fn hub_claim_event(&self, event: u64, player: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "INSERT INTO hub_event_claims (event_id, player_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(event))
            .bind(to_db(player))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    pub async fn hub_create_raid(&self, new: &NewRaid, starts_on: &str) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_raids
                     (title, species, level, health, remaining, starts_on, ends_on, reward)
                 VALUES ($1, $2, $3, $4, $4, $5, $6, $7) RETURNING id",
            )
            .bind(new.title.trim())
            .bind(&new.species)
            .bind(i32::try_from(new.level).unwrap_or(1))
            .bind(to_db(new.health))
            .bind(starts_on)
            .bind(&new.ends_on)
            .bind(json(&new.reward)?)
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    /// Every raid, newest first.
    pub async fn hub_raids(&self) -> Result<Vec<StoredRaid>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {RAID_COLUMNS} FROM hub_raids ORDER BY id DESC"
            )))
            .fetch_all()
            .await?;
        rows.iter().map(raid).collect()
    }

    /// The newest raid that has started and ends on `since` or later.
    pub async fn hub_current_raid(&self, today: &str, since: &str) -> Result<Option<StoredRaid>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {RAID_COLUMNS} FROM hub_raids WHERE starts_on <= $1 AND ends_on >= $2
                 ORDER BY id DESC LIMIT 1"
            )))
            .bind(today)
            .bind(since)
            .fetch_optional()
            .await?;
        row.as_ref().map(raid).transpose()
    }

    pub async fn hub_raid(&self, id: u64) -> Result<Option<StoredRaid>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {RAID_COLUMNS} FROM hub_raids WHERE id = $1"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        row.as_ref().map(raid).transpose()
    }

    /// What `player` did in a raid: the damage, a hit on `today`, a claim.
    pub async fn hub_raid_player(
        &self,
        raid: u64,
        player: u64,
        today: &str,
    ) -> Result<(u64, bool, bool)> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT coalesce(sum(damage), 0)::bigint AS damage,
                        bool_or(day = $3) AS today,
                        EXISTS (SELECT 1 FROM hub_raid_claims
                                WHERE raid_id = $1 AND player_id = $2) AS claimed
                 FROM hub_raid_hits WHERE raid_id = $1 AND player_id = $2",
            )
            .bind(to_db(raid))
            .bind(to_db(player))
            .bind(today)
            .fetch_one()
            .await?;
        let today: Option<bool> = row.try_get("today")?;
        Ok((
            big(&row, "damage")?,
            today.unwrap_or(false),
            row.try_get("claimed")?,
        ))
    }

    /// Records a hit and takes its damage off the pool, in one transaction.
    /// None when the player hit on `day` already or the boss is down.
    pub async fn hub_raid_hit(
        &self,
        raid: u64,
        player: u64,
        day: &str,
        damage: u64,
    ) -> Result<Option<u64>> {
        let mut tx = conn()?.begin().await?;
        let left = tx
            .query("SELECT remaining FROM hub_raids WHERE id = $1 FOR UPDATE")
            .bind(to_db(raid))
            .fetch_optional()
            .await?;
        let Some(left) = left else { return Ok(None) };
        let left = big(&left, "remaining")?;
        if left == 0 {
            return Ok(None);
        }
        let dealt = damage.min(left);
        let done = tx
            .query(
                "INSERT INTO hub_raid_hits (raid_id, player_id, day, damage)
                 VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
            )
            .bind(to_db(raid))
            .bind(to_db(player))
            .bind(day)
            .bind(to_db(dealt))
            .execute()
            .await?;
        if done.rows_affected() != 1 {
            return Ok(None);
        }
        tx.query("UPDATE hub_raids SET remaining = $2 WHERE id = $1")
            .bind(to_db(raid))
            .bind(to_db(left - dealt))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(Some(dealt))
    }

    /// Records a claim; false when it was claimed before.
    pub async fn hub_claim_raid(&self, raid: u64, player: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "INSERT INTO hub_raid_claims (raid_id, player_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(raid))
            .bind(to_db(player))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// Damage to a raid by player, of ranked instances.
    pub async fn hub_raid_board(&self, raid: u64, instance: Option<u64>) -> Result<Vec<BoardRow>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT p.id, p.name, i.name AS instance, sum(h.damage)::bigint AS value
                 FROM hub_raid_hits h JOIN hub_players p ON p.id = h.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE h.raid_id = $1 AND {RANKED_INSTANCE}
                   AND ($2::bigint IS NULL OR i.id = $2)
                 GROUP BY p.id, p.name, i.name ORDER BY value DESC, p.id"
            )))
            .bind(to_db(raid))
            .bind(instance.map(to_db))
            .fetch_all()
            .await?;
        board_rows(&rows)
    }

    pub async fn hub_recipes_shared_today(&self, player: u64) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT count(*) AS n FROM hub_recipes WHERE player_id = $1
                 AND at >= (date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC')",
            )
            .bind(to_db(player))
            .fetch_one()
            .await?;
        let n: i64 = row.try_get("n")?;
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }

    pub async fn hub_share_recipe(&self, player: u64, recipe: &RecipeFields) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_recipes (player_id, title, tags, recipe)
                 VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(to_db(player))
            .bind(&recipe.title)
            .bind(json(&recipe.tags)?)
            .bind(json(recipe)?)
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    /// Shared recipes of instances that are not banned, most cooked first;
    /// with `search`, those whose title holds it.
    pub async fn hub_recipes(
        &self,
        search: Option<&str>,
        player: u64,
        limit: u32,
    ) -> Result<Vec<SharedRecipeSummary>> {
        let pattern = search.map(|s| {
            let escaped = s
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        });
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {RECIPE_COLUMNS} FROM hub_recipes r
                 JOIN hub_players p ON p.id = r.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE i.banned_at IS NULL AND ($1::text IS NULL OR r.title ILIKE $1)
                 ORDER BY r.cooks DESC, r.id DESC LIMIT $2"
            )))
            .bind(pattern)
            .bind(i64::from(limit))
            .fetch_all()
            .await?;
        rows.iter().map(|row| recipe_summary(row, player)).collect()
    }

    pub async fn hub_recipe(
        &self,
        id: u64,
        player: u64,
    ) -> Result<Option<(SharedRecipeSummary, RecipeFields, u64)>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {RECIPE_COLUMNS}, r.recipe FROM hub_recipes r
                 JOIN hub_players p ON p.id = r.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE r.id = $1 AND i.banned_at IS NULL"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let text: String = row.try_get("recipe")?;
        let fields = serde_json::from_str(&text).map_err(|e| StoreError::Backend(e.to_string()))?;
        let author = from_db(row.try_get("player_id")?);
        Ok(Some((recipe_summary(&row, player)?, fields, author)))
    }

    /// Counts a cook once a player; false when they cooked it before.
    pub async fn hub_cook_recipe(&self, recipe: u64, player: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "INSERT INTO hub_recipe_cooks (recipe_id, player_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(recipe))
            .bind(to_db(player))
            .execute()
            .await?;
        if done.rows_affected() == 1 {
            tx.query("UPDATE hub_recipes SET cooks = cooks + 1 WHERE id = $1")
                .bind(to_db(recipe))
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    pub async fn save_recipe_copy(&self, user: UserId, recipe: u64, hub_recipe: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO online_recipe_copies (recipe_id, user_id, hub_recipe)
             VALUES ($1, $2, $3) ON CONFLICT (recipe_id) DO UPDATE SET hub_recipe = $3",
        )
        .bind(to_db(recipe))
        .bind(to_db(user.0))
        .bind(to_db(hub_recipe))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The shared recipe a recipe of the person was copied from.
    pub async fn recipe_copy_of(&self, user: UserId, recipe: u64) -> Result<Option<u64>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT hub_recipe FROM online_recipe_copies WHERE recipe_id = $1 AND user_id = $2",
            )
            .bind(to_db(recipe))
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        row.map(|row| Ok(from_db(row.try_get("hub_recipe")?)))
            .transpose()
    }
}
