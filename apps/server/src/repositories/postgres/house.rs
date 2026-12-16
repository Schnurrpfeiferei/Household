//! Storage of houses (#257): the layout of each person's room (pieces as
//! JSON) and the furniture they own. The service checks every layout first.

use super::*;
use crate::protocol::house::{HouseLayout, Placed};

/// A layout as stored: wallpaper, floor and the pieces as JSON.
fn layout_of(row: &PgRow) -> Result<HouseLayout> {
    let pieces: String = row.try_get("pieces")?;
    Ok(HouseLayout {
        wallpaper: row.try_get("wallpaper")?,
        floor: row.try_get("floor")?,
        // A layout the code can no longer read shows an empty room rather than failing.
        pieces: serde_json::from_str::<Vec<Placed>>(&pieces).unwrap_or_default(),
    })
}

impl Repository {
    /// The house of `user`: its layout and the furniture owned. A person who
    /// has none yet gets `layout` and `owned`, stored.
    pub async fn house(
        &self,
        user: UserId,
        layout: &HouseLayout,
        owned: &[(String, u32)],
    ) -> Result<(HouseLayout, Vec<(String, u32)>)> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let made = tx
            .query(
                "INSERT INTO houses (user_id, wallpaper, floor, pieces) VALUES ($1, $2, $3, $4)
                 ON CONFLICT (user_id) DO NOTHING RETURNING user_id",
            )
            .bind(me)
            .bind(&layout.wallpaper)
            .bind(&layout.floor)
            .bind(serde_json::to_string(&layout.pieces).unwrap_or_else(|_| "[]".to_owned()))
            .fetch_optional()
            .await?;
        if made.is_some() {
            for (piece, count) in owned {
                tx.query("INSERT INTO house_furniture (user_id, piece, count) VALUES ($1, $2, $3)")
                    .bind(me)
                    .bind(piece)
                    .bind(i32::try_from(*count).unwrap_or(i32::MAX))
                    .execute()
                    .await?;
            }
        }
        let row = tx
            .query("SELECT wallpaper, floor, pieces FROM houses WHERE user_id = $1")
            .bind(me)
            .fetch_one()
            .await?;
        let layout = layout_of(&row)?;
        let rows = tx
            .query("SELECT piece, count FROM house_furniture WHERE user_id = $1 AND count > 0 ORDER BY piece")
            .bind(me)
            .fetch_all()
            .await?;
        let mut owned = Vec::new();
        for row in &rows {
            let count: i32 = row.try_get("count")?;
            owned.push((
                row.try_get("piece")?,
                u32::try_from(count).unwrap_or_default(),
            ));
        }
        tx.commit().await?;
        Ok((layout, owned))
    }

    /// The layout of `user`'s house, if they have one.
    pub async fn house_layout(&self, user: UserId) -> Result<Option<HouseLayout>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT wallpaper, floor, pieces FROM houses WHERE user_id = $1")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        row.as_ref().map(layout_of).transpose()
    }

    /// Replaces the layout. The service has checked it.
    pub async fn set_house_layout(&self, user: UserId, layout: &HouseLayout) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "UPDATE houses SET wallpaper = $2, floor = $3, pieces = $4, updated_at = now() WHERE user_id = $1",
        )
        .bind(to_db(user.0))
        .bind(&layout.wallpaper)
        .bind(&layout.floor)
        .bind(serde_json::to_string(&layout.pieces).unwrap_or_else(|_| "[]".to_owned()))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Takes `recipe` from the pocket of `user` and adds one `piece`, or
    /// changes nothing and answers false when an item is short.
    pub async fn craft(&self, user: UserId, piece: &str, recipe: &[(&str, u32)]) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        for (item, need) in recipe {
            let need = i32::try_from(*need).unwrap_or(i32::MAX);
            let taken = tx
                .query(
                    "UPDATE world_pocket SET count = count - $3
                     WHERE user_id = $1 AND item = $2 AND count >= $3 RETURNING count",
                )
                .bind(me)
                .bind(*item)
                .bind(need)
                .fetch_optional()
                .await?;
            if taken.is_none() {
                // Dropping the transaction rolls back what was taken so far.
                return Ok(false);
            }
        }
        tx.query(
            "INSERT INTO house_furniture (user_id, piece, count) VALUES ($1, $2, 1)
             ON CONFLICT (user_id, piece) DO UPDATE SET count = house_furniture.count + 1",
        )
        .bind(me)
        .bind(piece)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Whether `a` and `b` are the same person or share a household.
    pub async fn shares_household(&self, a: UserId, b: UserId) -> Result<bool> {
        if a == b {
            return Ok(true);
        }
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT 1 FROM household_members x JOIN household_members y
                   ON x.household_id = y.household_id
                 WHERE x.user_id = $1 AND y.user_id = $2 LIMIT 1",
            )
            .bind(to_db(a.0))
            .bind(to_db(b.0))
            .fetch_optional()
            .await?;
        Ok(row.is_some())
    }
}
