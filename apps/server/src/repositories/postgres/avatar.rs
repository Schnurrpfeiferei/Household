//! Storage of avatars: the free colours, the clothes a person unlocked and what
//! they wear. The catalog says what exists and what is free; the service checks
//! against it before it calls any of this.

use super::*;
use crate::protocol::avatar::{AvatarLook, Slot, Worn};
use crate::protocol::quest::Rarity;
use crate::quests::CATALOG;
use crate::repositories::{OpenedItem, UnlockedItem};

impl Repository {
    /// The avatar of `user`: the colours and what is worn. A person who has
    /// none yet gets `default` and the `outfit`, stored, so that the avatar is
    /// the same from then on and on every device.
    pub async fn avatar(
        &self,
        user: UserId,
        default: &AvatarLook,
        outfit: &[Worn],
    ) -> Result<(AvatarLook, Vec<Worn>)> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let made = tx
            .query(
                "INSERT INTO avatars (user_id, skin, hair_color, underwear_color)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (user_id) DO NOTHING RETURNING user_id",
            )
            .bind(me)
            .bind(&default.skin)
            .bind(&default.hair_color)
            .bind(&default.underwear_color)
            .fetch_optional()
            .await?;
        if made.is_some() {
            for worn in outfit {
                tx.query("INSERT INTO avatar_worn (user_id, slot, item) VALUES ($1, $2, $3)")
                    .bind(me)
                    .bind(worn.slot.as_str())
                    .bind(&worn.item)
                    .execute()
                    .await?;
            }
        }
        let row = tx
            .query("SELECT skin, hair_color, underwear_color FROM avatars WHERE user_id = $1")
            .bind(me)
            .fetch_one()
            .await?;
        let look = AvatarLook {
            skin: row.try_get("skin")?,
            hair_color: row.try_get("hair_color")?,
            underwear_color: row.try_get("underwear_color")?,
        };
        let rows = tx
            .query("SELECT slot, item FROM avatar_worn WHERE user_id = $1 ORDER BY slot")
            .bind(me)
            .fetch_all()
            .await?;
        let mut worn = Vec::new();
        for row in &rows {
            let slot: String = row.try_get("slot")?;
            // A slot the server no longer knows is not shown.
            if let Some(slot) = Slot::parse(&slot) {
                worn.push(Worn {
                    slot,
                    item: row.try_get("item")?,
                });
            }
        }
        tx.commit().await?;
        Ok((look, worn))
    }

    /// Sets the colours. The service has checked every value.
    pub async fn set_look(&self, user: UserId, look: &AvatarLook) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO avatars (user_id, skin, hair_color, underwear_color)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id) DO UPDATE SET skin = EXCLUDED.skin,
                 hair_color = EXCLUDED.hair_color,
                 underwear_color = EXCLUDED.underwear_color, updated_at = now()",
        )
        .bind(to_db(user.0))
        .bind(&look.skin)
        .bind(&look.hair_color)
        .bind(&look.underwear_color)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The items a person unlocked (not the ones everybody has).
    pub async fn unlocked_items(&self, user: UserId) -> Result<Vec<UnlockedItem>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT item, (extract(epoch FROM first_at) * 1000)::bigint AS first_ms
                 FROM wardrobe WHERE user_id = $1 ORDER BY first_at, item",
            )
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut out = Vec::new();
        for row in &rows {
            out.push(UnlockedItem {
                key: row.try_get("item")?,
                first_at_ms: from_db(row.try_get("first_ms")?),
            });
        }
        Ok(out)
    }

    /// Puts `item` on in `slot`, replacing what was there, or empties the slot
    /// for `None`. The service has checked that the item exists, fits the slot
    /// and is unlocked.
    pub async fn set_worn(&self, user: UserId, slot: Slot, item: Option<&str>) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        match item {
            None => {
                tx.query("DELETE FROM avatar_worn WHERE user_id = $1 AND slot = $2")
                    .bind(me)
                    .bind(slot.as_str())
                    .execute()
                    .await?;
            }
            Some(item) => {
                tx.query(
                    "INSERT INTO avatar_worn (user_id, slot, item) VALUES ($1, $2, $3)
                     ON CONFLICT (user_id, slot) DO UPDATE SET item = EXCLUDED.item",
                )
                .bind(me)
                .bind(slot.as_str())
                .bind(item)
                .execute()
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// Opens a clothing chest: rolls one item the person does not own and
    /// unlocks it. A chest that was opened already gives what it gave then and
    /// `roll` is ignored, so a retry shows the same item and adds it once.
    /// `None` when nothing is left to unlock, or the chest gave a creature then.
    pub async fn open_clothing_chest(
        &self,
        user: UserId,
        chest: u64,
        roll: u64,
    ) -> Result<Option<OpenedItem>> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let row = tx
            .query(
                "SELECT key, opened_at IS NOT NULL AS opened, item, rarity
                 FROM chests WHERE id = $1 AND user_id = $2 FOR UPDATE",
            )
            .bind(to_db(chest))
            .bind(me)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchChest)?;
        let key: String = row.try_get("key")?;
        let (item, rarity) = if row.try_get::<bool, _>("opened")? {
            // A clothing chest that gave a creature (the person owned
            // everything) has no item: the caller shows that creature again.
            let stored: Option<String> = row.try_get("item")?;
            let rarity: String = row.try_get("rarity")?;
            let Some(stored) = stored else {
                return Ok(None);
            };
            (stored, Rarity::parse(&rarity).unwrap_or(Rarity::Common))
        } else {
            // The roll sees what is owned now, in the same transaction that
            // writes the new item, so two chests opened together never give the
            // same one: the person's openings queue up on this lock.
            tx.query("SELECT pg_advisory_xact_lock($1) AS locked")
                .bind(me)
                .fetch_one()
                .await?;
            let rows = tx
                .query("SELECT item FROM wardrobe WHERE user_id = $1")
                .bind(me)
                .fetch_all()
                .await?;
            let mut owned = Vec::new();
            for row in &rows {
                owned.push(row.try_get::<String, _>("item")?);
            }
            let Some(def) = CATALOG.open_clothing(&key, roll, &owned) else {
                return Ok(None);
            };
            tx.query("INSERT INTO wardrobe (user_id, item, rarity) VALUES ($1, $2, $3)")
                .bind(me)
                .bind(def.key)
                .bind(def.rarity.as_str())
                .execute()
                .await?;
            tx.query(
                "UPDATE chests SET opened_at = now(), item = $2, rarity = $3, was_new = TRUE
                 WHERE id = $1",
            )
            .bind(to_db(chest))
            .bind(def.key)
            .bind(def.rarity.as_str())
            .execute()
            .await?;
            (def.key.to_owned(), def.rarity)
        };
        tx.commit().await?;
        Ok(Some(OpenedItem {
            chest,
            chest_key: key,
            item,
            rarity,
            is_new: true,
            count: 1,
        }))
    }
}
