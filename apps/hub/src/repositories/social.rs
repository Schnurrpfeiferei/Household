//! Storage of friends, visits, likes, gifts and trades at the Hub (#285).

use super::*;
use crate::protocol::house::HouseLayout;
use crate::protocol::hub::{Friend, Friends, Gift, ShowcaseCreature, TradeItem, TradeStatus};

/// A trade as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTrade {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub give: TradeItem,
    pub want: TradeItem,
    pub status: TradeStatus,
    pub claimed: bool,
    pub at_ms: u64,
}

const FRIEND_COLUMNS: &str = "p.id, p.name, i.name AS instance";

fn friend(row: &PgRow) -> Result<Friend> {
    Ok(Friend {
        id: from_db(row.try_get("id")?),
        name: row.try_get("name")?,
        instance: row.try_get("instance")?,
    })
}

fn item(text: &str) -> TradeItem {
    serde_json::from_str(text).unwrap_or(TradeItem {
        kind: crate::protocol::hub::TradeKind::Item,
        key: String::new(),
        count: 0,
    })
}

const TRADE_COLUMNS: &str = "id, from_player, to_player, give, want, status, claimed,
    (extract(epoch FROM at) * 1000)::bigint AS at_ms";

fn trade(row: &PgRow) -> Result<StoredTrade> {
    let give: String = row.try_get("give")?;
    let want: String = row.try_get("want")?;
    let status: String = row.try_get("status")?;
    Ok(StoredTrade {
        id: from_db(row.try_get("id")?),
        from: from_db(row.try_get("from_player")?),
        to: from_db(row.try_get("to_player")?),
        give: item(&give),
        want: item(&want),
        status: TradeStatus::parse(&status).unwrap_or(TradeStatus::Cancelled),
        claimed: row.try_get("claimed")?,
        at_ms: from_db(row.try_get("at_ms")?),
    })
}

impl Repository {
    pub async fn hub_player_by_code(&self, code: &str) -> Result<Option<super::HubPlayer>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT id, instance_id, local_user, name, friend_code FROM hub_players
                 WHERE friend_code = $1",
            )
            .bind(code)
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(super::instances::hub_player).transpose()?)
    }

    /// A player as others see them, unless their instance is banned.
    pub async fn hub_friend(&self, id: u64) -> Result<Option<Friend>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {FRIEND_COLUMNS} FROM hub_players p
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE p.id = $1 AND i.banned_at IS NULL"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        row.as_ref().map(friend).transpose()
    }

    pub async fn hub_friends_of(&self, player: u64) -> Result<Friends> {
        let mut tx = conn()?.begin().await?;
        let mut lists = Vec::new();
        for sql in [
            "SELECT {C} FROM hub_friends f JOIN hub_players p ON p.id = f.friend_id
             JOIN hub_instances i ON i.id = p.instance_id
             WHERE f.player_id = $1 AND i.banned_at IS NULL ORDER BY p.name, p.id",
            "SELECT {C} FROM hub_friend_requests r JOIN hub_players p ON p.id = r.from_player
             JOIN hub_instances i ON i.id = p.instance_id
             WHERE r.to_player = $1 AND i.banned_at IS NULL ORDER BY r.at",
            "SELECT {C} FROM hub_friend_requests r JOIN hub_players p ON p.id = r.to_player
             JOIN hub_instances i ON i.id = p.instance_id
             WHERE r.from_player = $1 AND i.banned_at IS NULL ORDER BY r.at",
        ] {
            let rows = tx
                .query(AssertSqlSafe(sql.replace("{C}", FRIEND_COLUMNS)))
                .bind(to_db(player))
                .fetch_all()
                .await?;
            lists.push(rows.iter().map(friend).collect::<Result<Vec<_>>>()?);
        }
        let outgoing = lists.pop().unwrap_or_default();
        let incoming = lists.pop().unwrap_or_default();
        let friends = lists.pop().unwrap_or_default();
        Ok(Friends {
            friends,
            incoming,
            outgoing,
        })
    }

    /// Asks `to` to be friends, or accepts when `to` asked first.
    /// Whether `from` asked `to` to be friends.
    pub async fn hub_friend_requested(&self, from: u64, to: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT 1 FROM hub_friend_requests WHERE from_player = $1 AND to_player = $2")
            .bind(to_db(from))
            .bind(to_db(to))
            .fetch_optional()
            .await?;
        Ok(row.is_some())
    }

    pub async fn hub_request_friend(&self, from: u64, to: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let asked = tx
            .query("DELETE FROM hub_friend_requests WHERE from_player = $1 AND to_player = $2")
            .bind(to_db(to))
            .bind(to_db(from))
            .execute()
            .await?;
        if asked.rows_affected() > 0 {
            for (a, b) in [(from, to), (to, from)] {
                tx.query(
                    "INSERT INTO hub_friends (player_id, friend_id) VALUES ($1, $2)
                     ON CONFLICT DO NOTHING",
                )
                .bind(to_db(a))
                .bind(to_db(b))
                .execute()
                .await?;
            }
        } else {
            tx.query(
                "INSERT INTO hub_friend_requests (from_player, to_player)
                 SELECT $1, $2 WHERE NOT EXISTS
                   (SELECT 1 FROM hub_friends WHERE player_id = $1 AND friend_id = $2)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(from))
            .bind(to_db(to))
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Ends a friendship or a request, either way.
    pub async fn hub_remove_friend(&self, a: u64, b: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "DELETE FROM hub_friends WHERE (player_id = $1 AND friend_id = $2)
             OR (player_id = $2 AND friend_id = $1)",
        )
        .bind(to_db(a))
        .bind(to_db(b))
        .execute()
        .await?;
        tx.query(
            "DELETE FROM hub_friend_requests WHERE (from_player = $1 AND to_player = $2)
             OR (from_player = $2 AND to_player = $1)",
        )
        .bind(to_db(a))
        .bind(to_db(b))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn hub_are_friends(&self, a: u64, b: u64) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT 1 AS one FROM hub_friends WHERE player_id = $1 AND friend_id = $2")
            .bind(to_db(a))
            .bind(to_db(b))
            .fetch_optional()
            .await?;
        Ok(row.is_some())
    }

    pub async fn hub_save_showcase(
        &self,
        player: u64,
        house: &HouseLayout,
        creatures: &[ShowcaseCreature],
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO hub_showcases (player_id, house, creatures) VALUES ($1, $2, $3)
             ON CONFLICT (player_id) DO UPDATE SET house = EXCLUDED.house,
               creatures = EXCLUDED.creatures, updated_at = now()",
        )
        .bind(to_db(player))
        .bind(serde_json::to_string(house).unwrap_or_default())
        .bind(serde_json::to_string(creatures).unwrap_or_else(|_| "[]".to_owned()))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn hub_showcase(
        &self,
        player: u64,
    ) -> Result<Option<(HouseLayout, Vec<ShowcaseCreature>)>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT house, creatures FROM hub_showcases WHERE player_id = $1")
            .bind(to_db(player))
            .fetch_optional()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let house: String = row.try_get("house")?;
        let creatures: String = row.try_get("creatures")?;
        let Ok(house) = serde_json::from_str(&house) else {
            return Ok(None);
        };
        Ok(Some((
            house,
            serde_json::from_str(&creatures).unwrap_or_default(),
        )))
    }

    /// One like a day from `from` to `to`. `false` when given already.
    pub async fn hub_like(&self, from: u64, to: u64, day: &str) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "INSERT INTO hub_likes (from_player, to_player, day) VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(from))
            .bind(to_db(to))
            .bind(day)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// All likes `to` got, the ones of `day`, and whether `from` gave one on `day`.
    pub async fn hub_likes(&self, from: u64, to: u64, day: &str) -> Result<(u32, u32, bool)> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT count(*) AS total,
                   count(*) FILTER (WHERE day = $3) AS today,
                   count(*) FILTER (WHERE day = $3 AND from_player = $1) AS mine
                 FROM hub_likes WHERE to_player = $2",
            )
            .bind(to_db(from))
            .bind(to_db(to))
            .bind(day)
            .fetch_one()
            .await?;
        let n = |name: &str| -> Result<u32> {
            let v: i64 = row.try_get(name)?;
            Ok(u32::try_from(v).unwrap_or_default())
        };
        Ok((n("total")?, n("today")?, n("mine")? > 0))
    }

    pub async fn hub_gifts_sent_today(&self, from: u64) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT count(*) AS n FROM hub_gifts WHERE from_player = $1
                 AND at >= (date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC')",
            )
            .bind(to_db(from))
            .fetch_one()
            .await?;
        let n: i64 = row.try_get("n")?;
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }

    pub async fn hub_send_gift(&self, from: u64, to: u64, item: &str, count: u32) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_gifts (from_player, to_player, item, count) VALUES ($1, $2, $3, $4)
                 RETURNING id",
            )
            .bind(to_db(from))
            .bind(to_db(to))
            .bind(item)
            .bind(i32::try_from(count).unwrap_or(i32::MAX))
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    /// Gifts `to` has not taken yet, oldest first.
    pub async fn hub_open_gifts(&self, to: u64) -> Result<Vec<Gift>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT g.id AS gift, g.item, g.count, (extract(epoch FROM g.at) * 1000)::bigint AS at_ms,
                   p.id, p.name, i.name AS instance
                 FROM hub_gifts g JOIN hub_players p ON p.id = g.from_player
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE g.to_player = $1 AND g.claimed_at IS NULL ORDER BY g.id",
            )
            .bind(to_db(to))
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| {
                let count: i32 = row.try_get("count")?;
                Ok(Gift {
                    id: from_db(row.try_get("gift")?),
                    from: friend(row)?,
                    item: row.try_get("item")?,
                    count: u32::try_from(count).unwrap_or_default(),
                    at_ms: from_db(row.try_get("at_ms")?),
                })
            })
            .collect()
    }

    /// Takes a gift once: its item and count, or none when it is not `to`'s
    /// or was taken already.
    pub async fn hub_claim_gift(&self, to: u64, gift: u64) -> Result<Option<(String, u32)>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "UPDATE hub_gifts SET claimed_at = now()
                 WHERE id = $1 AND to_player = $2 AND claimed_at IS NULL RETURNING item, count",
            )
            .bind(to_db(gift))
            .bind(to_db(to))
            .fetch_optional()
            .await?;
        tx.commit().await?;
        let Some(row) = row else { return Ok(None) };
        let count: i32 = row.try_get("count")?;
        Ok(Some((
            row.try_get("item")?,
            u32::try_from(count).unwrap_or_default(),
        )))
    }

    pub async fn hub_offer_trade(
        &self,
        from: u64,
        to: u64,
        give: &TradeItem,
        want: &TradeItem,
    ) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_trades (from_player, to_player, give, want) VALUES ($1, $2, $3, $4)
                 RETURNING id",
            )
            .bind(to_db(from))
            .bind(to_db(to))
            .bind(serde_json::to_string(give).unwrap_or_default())
            .bind(serde_json::to_string(want).unwrap_or_default())
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    pub async fn hub_trade(&self, id: u64) -> Result<Option<StoredTrade>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {TRADE_COLUMNS} FROM hub_trades WHERE id = $1"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        row.as_ref().map(trade).transpose()
    }

    /// Moves an open trade to `status`. `false` when it is not open any more,
    /// so of two moves that race only one wins.
    pub async fn hub_close_trade(&self, id: u64, status: TradeStatus) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query("UPDATE hub_trades SET status = $2 WHERE id = $1 AND status = 'open'")
            .bind(to_db(id))
            .bind(status.as_str())
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// The offerer takes what a finished or declined trade gives back, once.
    pub async fn hub_claim_trade(&self, id: u64, from: u64) -> Result<Option<StoredTrade>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "UPDATE hub_trades SET claimed = true WHERE id = $1 AND from_player = $2
                 AND status IN ('done', 'declined') AND NOT claimed RETURNING {TRADE_COLUMNS}"
            )))
            .bind(to_db(id))
            .bind(to_db(from))
            .fetch_optional()
            .await?;
        tx.commit().await?;
        row.as_ref().map(trade).transpose()
    }

    /// Trades that wait on `player`: open ones either way, and the person's
    /// own finished or declined offers not claimed yet.
    pub async fn hub_trades_of(&self, player: u64) -> Result<Vec<StoredTrade>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {TRADE_COLUMNS} FROM hub_trades
                 WHERE (status = 'open' AND (from_player = $1 OR to_player = $1))
                    OR (from_player = $1 AND status IN ('done', 'declined') AND NOT claimed)
                 ORDER BY id"
            )))
            .bind(to_db(player))
            .fetch_all()
            .await?;
        rows.iter().map(trade).collect()
    }
}
