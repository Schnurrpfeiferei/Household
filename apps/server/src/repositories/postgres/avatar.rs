//! Storage of avatars: the base look, the equipment a person owns and what
//! they wear. The catalog says what values exist; the service checks against
//! it before it calls any of this.

use super::*;
use crate::protocol::avatar::{AvatarLook, Slot, Worn};
use crate::protocol::quest::Rarity;
use crate::repositories::{OpenedItem, OwnedItem};

impl Repository {
    /// The avatar of `user`: the base look and what is worn. A person who has
    /// none yet gets `default`, stored, so that the look is the same from then
    /// on and on every device.
    pub async fn avatar(
        &self,
        user: UserId,
        default: &AvatarLook,
    ) -> Result<(AvatarLook, Vec<Worn>)> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        tx.query(
            "INSERT INTO avatars (user_id, skin, hair_style, hair_color, face)
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT (user_id) DO NOTHING",
        )
        .bind(me)
        .bind(&default.skin)
        .bind(&default.hair_style)
        .bind(&default.hair_color)
        .bind(&default.face)
        .execute()
        .await?;
        let row = tx
            .query("SELECT skin, hair_style, hair_color, face FROM avatars WHERE user_id = $1")
            .bind(me)
            .fetch_one()
            .await?;
        let look = AvatarLook {
            skin: row.try_get("skin")?,
            hair_style: row.try_get("hair_style")?,
            hair_color: row.try_get("hair_color")?,
            face: row.try_get("face")?,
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
        Ok((look, worn))
    }

    /// Sets the base look. The service has checked every value.
    pub async fn set_look(&self, user: UserId, look: &AvatarLook) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO avatars (user_id, skin, hair_style, hair_color, face)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (user_id) DO UPDATE SET skin = EXCLUDED.skin,
                 hair_style = EXCLUDED.hair_style, hair_color = EXCLUDED.hair_color,
                 face = EXCLUDED.face, updated_at = now()",
        )
        .bind(to_db(user.0))
        .bind(&look.skin)
        .bind(&look.hair_style)
        .bind(&look.hair_color)
        .bind(&look.face)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The equipment a person owns.
    pub async fn owned_equipment(&self, user: UserId) -> Result<Vec<OwnedItem>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT item, rarity, count, (extract(epoch FROM first_at) * 1000)::bigint AS first_ms
                 FROM equipment WHERE user_id = $1 ORDER BY first_at, item",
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

    /// Puts `item` on in `slot`, replacing what was there, or empties the slot
    /// for `None`. Only equipment the person owns can be put on.
    pub async fn set_worn(&self, user: UserId, slot: Slot, item: Option<&str>) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let Some(item) = item else {
            tx.query("DELETE FROM avatar_worn WHERE user_id = $1 AND slot = $2")
                .bind(me)
                .bind(slot.as_str())
                .execute()
                .await?;
            tx.commit().await?;
            return Ok(());
        };
        let owned = tx
            .query("SELECT 1 AS one FROM equipment WHERE user_id = $1 AND item = $2 AND count > 0")
            .bind(me)
            .bind(item)
            .fetch_optional()
            .await?;
        if owned.is_none() {
            return Err(StoreError::NoSuchEquipment);
        }
        tx.query(
            "INSERT INTO avatar_worn (user_id, slot, item) VALUES ($1, $2, $3)
             ON CONFLICT (user_id, slot) DO UPDATE SET item = EXCLUDED.item",
        )
        .bind(me)
        .bind(slot.as_str())
        .bind(item)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Opens an equipment chest and puts `item` in the person's equipment. A
    /// chest that was opened already gives what it gave then, and `item` is
    /// ignored, so a retry shows the same item and adds it once.
    pub async fn open_equipment_chest(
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
        let (item, rarity, is_new) = match row.try_get::<bool, _>("opened")? {
            true => {
                // A chest that dropped a creature has no item: not this kind.
                let stored: Option<String> = row.try_get("item")?;
                let rarity: String = row.try_get("rarity")?;
                (
                    stored.ok_or(StoreError::NoSuchChest)?,
                    Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                    row.try_get::<bool, _>("was_new")?,
                )
            }
            false => {
                let owned = tx
                    .query(
                        "INSERT INTO equipment (user_id, item, rarity, count) VALUES ($1, $2, $3, 1)
                         ON CONFLICT (user_id, item) DO UPDATE SET count = equipment.count + 1
                         RETURNING count",
                    )
                    .bind(me)
                    .bind(item)
                    .bind(rarity.as_str())
                    .fetch_one()
                    .await?;
                let count: i32 = owned.try_get("count")?;
                let is_new = count == 1;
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
            }
        };
        let count: i32 = tx
            .query("SELECT count FROM equipment WHERE user_id = $1 AND item = $2")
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
}
