//! Storage of the world's pocket (#255): counts per item, and the spots each
//! person used on each day. The service checks every key first.

use super::*;

impl Repository {
    /// The items of `user` with their counts, and the spots used on `day`.
    pub async fn pocket(
        &self,
        user: UserId,
        day: &str,
    ) -> Result<(Vec<(String, u32)>, Vec<String>)> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let rows = tx
            .query("SELECT item, count FROM world_pocket WHERE user_id = $1 AND count > 0 ORDER BY item")
            .bind(me)
            .fetch_all()
            .await?;
        let mut items = Vec::new();
        for row in &rows {
            let count: i32 = row.try_get("count")?;
            items.push((
                row.try_get("item")?,
                u32::try_from(count).unwrap_or_default(),
            ));
        }
        let rows = tx
            .query("SELECT spot FROM world_gathered WHERE user_id = $1 AND day = $2::date ORDER BY spot")
            .bind(me)
            .bind(day)
            .fetch_all()
            .await?;
        let mut gathered = Vec::new();
        for row in &rows {
            gathered.push(row.try_get("spot")?);
        }
        Ok((items, gathered))
    }

    /// Records `spot` as used on `day` and adds one `item` to the pocket.
    /// `Some(false)` when the spot was already used that day, `None` when the
    /// person already gathered `limit` things that day.
    pub async fn gather(
        &self,
        user: UserId,
        spot: &str,
        item: &str,
        day: &str,
        limit: u32,
    ) -> Result<Option<bool>> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // One gather at a time per person, so the limit holds under races.
        tx.query(
            "SELECT pg_advisory_xact_lock(hashtext('world_gather:' || $1::text)::bigint) AS locked",
        )
        .bind(me)
        .fetch_one()
        .await?;
        let used = tx
            .query(
                "SELECT 1 FROM world_gathered WHERE user_id = $1 AND day = $2::date AND spot = $3",
            )
            .bind(me)
            .bind(day)
            .bind(spot)
            .fetch_optional()
            .await?;
        if used.is_some() {
            return Ok(Some(false));
        }
        let row = tx
            .query("SELECT count(*) AS n FROM world_gathered WHERE user_id = $1 AND day = $2::date")
            .bind(me)
            .bind(day)
            .fetch_one()
            .await?;
        let n: i64 = row.try_get("n")?;
        if n >= i64::from(limit) {
            return Ok(None);
        }
        tx.query(
            "INSERT INTO world_gathered (user_id, day, spot, item) VALUES ($1, $2::date, $3, $4)",
        )
        .bind(me)
        .bind(day)
        .bind(spot)
        .bind(item)
        .execute()
        .await?;
        tx.query(
            "INSERT INTO world_pocket (user_id, item, count) VALUES ($1, $2, 1)
             ON CONFLICT (user_id, item) DO UPDATE SET count = world_pocket.count + 1",
        )
        .bind(me)
        .bind(item)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(Some(true))
    }
}
