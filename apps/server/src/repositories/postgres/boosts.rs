//! Storage of boost items and of what using them did. The catalog says what
//! each item does; the effect is worked out by [`crate::quests::apply_boost`].

use super::*;
use crate::protocol::boost::Blocked;
use crate::protocol::quest::{Rarity, Stats};
use crate::quests::{BoostDef, apply_boost};
use crate::repositories::{OpenedItem, OwnedItem};

/// What a use did, as storage keeps it so that a repeated request gets the same
/// answer. The service adds the creature and the count as they are now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct UsedBoost {
    pub item: String,
    pub species: String,
    pub used: bool,
    pub blocked: Option<String>,
    pub experience_gained: u32,
    pub level_before: u32,
    pub level: u32,
    pub stat: Option<String>,
    pub stat_gained: u32,
}

impl Repository {
    /// The boost items a person has, with at least one of each.
    pub async fn owned_boosts(&self, user: UserId) -> Result<Vec<OwnedItem>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT item, rarity, count, (extract(epoch FROM first_at) * 1000)::bigint AS first_ms
                 FROM boost_items WHERE user_id = $1 AND count > 0 ORDER BY first_at, item",
            )
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut out = Vec::new();
        for row in &rows {
            let rarity: String = row.try_get("rarity")?;
            let count: i32 = row.try_get("count")?;
            out.push(OwnedItem {
                key: row.try_get("item")?,
                rarity: Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                count: u32::try_from(count).unwrap_or_default(),
                first_at_ms: from_db(row.try_get("first_ms")?),
            });
        }
        Ok(out)
    }

    /// How many of `item` a person has.
    pub async fn boost_count(&self, user: UserId, item: &str) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT count FROM boost_items WHERE user_id = $1 AND item = $2")
            .bind(to_db(user.0))
            .bind(item)
            .fetch_optional()
            .await?;
        let count: i32 = match row {
            Some(row) => row.try_get("count")?,
            None => 0,
        };
        Ok(u32::try_from(count).unwrap_or_default())
    }

    /// Opens a boost chest and adds `item` to the person's items. A chest that
    /// was opened already gives what it gave then, and `item` is ignored, so a
    /// retry shows the same item and adds it once.
    pub async fn open_boost_chest(
        &self,
        user: UserId,
        chest: u64,
        item: &str,
        rarity: Rarity,
    ) -> Result<OpenedItem> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let row = tx
            .query(
                "SELECT key, opened_at IS NOT NULL AS opened, item, rarity, was_new
                 FROM chests WHERE id = $1 AND user_id = $2 FOR UPDATE",
            )
            .bind(to_db(chest))
            .bind(me)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchChest)?;
        let key: String = row.try_get("key")?;
        let (item, rarity, is_new) = if row.try_get::<bool, _>("opened")? {
            let stored: Option<String> = row.try_get("item")?;
            let rarity: String = row.try_get("rarity")?;
            (
                stored.ok_or(StoreError::NoSuchChest)?,
                Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                row.try_get::<bool, _>("was_new")?,
            )
        } else {
            // Whether it is the first of its kind: the person never had one.
            let had = tx
                .query("SELECT 1 AS one FROM boost_items WHERE user_id = $1 AND item = $2")
                .bind(me)
                .bind(item)
                .fetch_optional()
                .await?;
            tx.query(
                "INSERT INTO boost_items (user_id, item, rarity, count) VALUES ($1, $2, $3, 1)
                 ON CONFLICT (user_id, item) DO UPDATE SET count = boost_items.count + 1",
            )
            .bind(me)
            .bind(item)
            .bind(rarity.as_str())
            .execute()
            .await?;
            let is_new = had.is_none();
            tx.query(
                "UPDATE chests SET opened_at = now(), item = $2, rarity = $3, was_new = $4
                 WHERE id = $1",
            )
            .bind(to_db(chest))
            .bind(item)
            .bind(rarity.as_str())
            .bind(is_new)
            .execute()
            .await?;
            (item.to_owned(), rarity, is_new)
        };
        let count: i32 = tx
            .query("SELECT count FROM boost_items WHERE user_id = $1 AND item = $2")
            .bind(me)
            .bind(&item)
            .fetch_one()
            .await?
            .try_get("count")?;
        tx.commit().await?;
        Ok(OpenedItem {
            chest,
            chest_key: key,
            item,
            rarity,
            is_new,
            count: u32::try_from(count).unwrap_or_default(),
        })
    }

    /// Uses one `boost` on the creature `species` in one step: takes one off the
    /// count and applies the effect together, or does nothing. `request_id`
    /// makes it safe to repeat: a request id that was used answers what it
    /// answered then and uses no second item. A creature the person does not own
    /// is [`StoreError::NoSuchCreature`], an item they do not have
    /// [`StoreError::NoSuchBoost`]. When the creature cannot take the effect
    /// (level cap, stat cap) nothing changes and the item is kept.
    pub async fn use_boost(
        &self,
        user: UserId,
        request_id: &str,
        boost: &BoostDef,
        species: &str,
    ) -> Result<UsedBoost> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // Locking the creature first makes two requests for it wait for each
        // other, so a repeat is seen as one.
        let row = tx
            .query(
                "SELECT level, experience, bonus_health, bonus_attack, bonus_defense, bonus_speed
                 FROM creatures WHERE user_id = $1 AND species = $2 AND count > 0 FOR UPDATE",
            )
            .bind(me)
            .bind(species)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchCreature)?;
        let before = tx
            .query("SELECT result FROM boost_uses WHERE user_id = $1 AND request_id = $2")
            .bind(me)
            .bind(request_id)
            .fetch_optional()
            .await?;
        if let Some(before) = before {
            let text: String = before.try_get("result")?;
            return serde_json::from_str(&text)
                .map_err(|e| StoreError::Backend(format!("a stored boost use: {e}")));
        }
        let have = tx
            .query("SELECT count FROM boost_items WHERE user_id = $1 AND item = $2 FOR UPDATE")
            .bind(me)
            .bind(boost.key)
            .fetch_optional()
            .await?;
        let count: i32 = match have {
            Some(have) => have.try_get("count")?,
            None => 0,
        };
        if count <= 0 {
            return Err(StoreError::NoSuchBoost);
        }
        let level: i32 = row.try_get("level")?;
        let experience: i32 = row.try_get("experience")?;
        let part = |column: &str| -> core::result::Result<u32, laravel::db::sqlx::Error> {
            Ok(u32::try_from(row.try_get::<i32, _>(column)?).unwrap_or(0))
        };
        let bonus = Stats {
            health: part("bonus_health")?,
            attack: part("bonus_attack")?,
            defense: part("bonus_defense")?,
            speed: part("bonus_speed")?,
        };
        let level = u32::try_from(level).unwrap_or(1).max(1);
        let effect = apply_boost(boost, level, u32::try_from(experience).unwrap_or(0), bonus);
        let used = UsedBoost {
            item: boost.key.to_owned(),
            species: species.to_owned(),
            used: effect.blocked.is_none(),
            blocked: effect.blocked.map(Blocked::as_str).map(str::to_owned),
            experience_gained: effect.experience_gained,
            level_before: level,
            level: effect.level,
            stat: boost
                .stat
                .filter(|_| effect.stat_gained > 0)
                .map(|s| s.as_str().to_owned()),
            stat_gained: effect.stat_gained,
        };
        if effect.blocked.is_some() {
            // Nothing happens and the item is kept; a retry sees the same state.
            return Ok(used);
        }
        tx.query(
            "UPDATE creatures SET level = $3, experience = $4, bonus_health = $5,
                    bonus_attack = $6, bonus_defense = $7, bonus_speed = $8
             WHERE user_id = $1 AND species = $2",
        )
        .bind(me)
        .bind(species)
        .bind(to_i32(effect.level))
        .bind(to_i32(effect.experience))
        .bind(to_i32(effect.bonus.health))
        .bind(to_i32(effect.bonus.attack))
        .bind(to_i32(effect.bonus.defense))
        .bind(to_i32(effect.bonus.speed))
        .execute()
        .await?;
        tx.query("UPDATE boost_items SET count = count - 1 WHERE user_id = $1 AND item = $2")
            .bind(me)
            .bind(boost.key)
            .execute()
            .await?;
        let text = serde_json::to_string(&used)
            .map_err(|e| StoreError::Backend(format!("a boost use: {e}")))?;
        tx.query("INSERT INTO boost_uses (user_id, request_id, result) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(request_id)
            .bind(text)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(used)
    }
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}
