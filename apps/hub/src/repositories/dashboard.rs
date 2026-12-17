//! What the dashboard shows (#300): counts and per-day series for the
//! overview, and the players. Only counts and public names, never what an
//! instance's people keep.

use serde::Serialize;

use super::*;

/// One bar or point of a chart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Point {
    pub label: String,
    pub value: u64,
}

/// The figures and charts of the overview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Overview {
    pub days: u32,
    pub servers: u64,
    pub verified: u64,
    pub ranked: u64,
    pub banned: u64,
    pub players: u64,
    pub sharing: u64,
    pub new_servers: Vec<Point>,
    pub new_players: Vec<Point>,
    pub duels: Vec<Point>,
    pub raid_hits: Vec<Point>,
    /// The servers with the most players.
    pub players_per_server: Vec<Point>,
}

/// A player in the dashboard's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerRow {
    pub id: u64,
    pub name: String,
    pub friend_code: String,
    pub server: String,
    pub shares_stats: bool,
    pub rating: Option<i64>,
    pub duels: u64,
    pub joined_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerPage {
    pub players: Vec<PlayerRow>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

pub const PLAYERS_PER_PAGE: u32 = 25;

fn points(rows: &[PgRow]) -> Result<Vec<Point>> {
    rows.iter()
        .map(|row| {
            let value: i64 = row.try_get("value")?;
            Ok(Point {
                label: row.try_get("label")?,
                value: from_db(value),
            })
        })
        .collect()
}

/// A count per day of `days`, from `{table}.{column}`, a time stamp. The
/// table and column are ours, never input.
async fn per_day(table: &str, column: &str, days: u32) -> Result<Vec<Point>> {
    let rows = conn()?
        .query(AssertSqlSafe(format!(
            "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(t.{column}) AS value
             FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
             LEFT JOIN {table} t ON t.{column}::date = d::date
             GROUP BY d ORDER BY d"
        )))
        .bind(i32::try_from(days).unwrap_or(30))
        .fetch_all()
        .await?;
    points(&rows)
}

impl Repository {
    pub async fn hub_overview(&self, days: u32) -> Result<Overview> {
        let row = conn()?
            .query(
                "SELECT
                   (SELECT count(*) FROM hub_instances) AS servers,
                   (SELECT count(*) FROM hub_instances WHERE verified_at IS NOT NULL) AS verified,
                   (SELECT count(*) FROM hub_instances
                      WHERE banned_at IS NULL AND ranked_from <= now()) AS ranked,
                   (SELECT count(*) FROM hub_instances WHERE banned_at IS NOT NULL) AS banned,
                   (SELECT count(*) FROM hub_players) AS players,
                   (SELECT count(*) FROM hub_players WHERE share_stats) AS sharing",
            )
            .fetch_one()
            .await?;
        let count = |name: &str| -> Result<u64> { Ok(from_db(row.try_get(name)?)) };
        let raid_hits = conn()?
            .query(
                "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(h.player_id) AS value
                 FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
                 LEFT JOIN hub_raid_hits h ON h.day = to_char(d::date, 'YYYY-MM-DD')
                 GROUP BY d ORDER BY d",
            )
            .bind(i32::try_from(days).unwrap_or(30))
            .fetch_all()
            .await?;
        let per_server = conn()?
            .query(
                "SELECT i.domain AS label, count(p.id) AS value
                 FROM hub_instances i JOIN hub_players p ON p.instance_id = i.id
                 GROUP BY i.id ORDER BY value DESC, i.domain LIMIT 8",
            )
            .fetch_all()
            .await?;
        Ok(Overview {
            days,
            servers: count("servers")?,
            verified: count("verified")?,
            ranked: count("ranked")?,
            banned: count("banned")?,
            players: count("players")?,
            sharing: count("sharing")?,
            new_servers: per_day("hub_instances", "created_at", days).await?,
            new_players: per_day("hub_players", "created_at", days).await?,
            duels: per_day("hub_duels", "at", days).await?,
            raid_hits: points(&raid_hits)?,
            players_per_server: points(&per_server)?,
        })
    }

    /// A page of players, newest first, whose name, friend code or server
    /// contains `search`.
    pub async fn hub_player_page(&self, search: &str, page: u32) -> Result<PlayerPage> {
        let page = page.max(1);
        let pattern = format!(
            "%{}%",
            search
                .trim()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        const FROM: &str = "FROM hub_players p JOIN hub_instances i ON i.id = p.instance_id";
        const WHERE: &str = "WHERE p.name ILIKE $1 OR p.friend_code ILIKE $1 OR i.domain ILIKE $1";
        let total = conn()?
            .query(AssertSqlSafe(format!(
                "SELECT count(*) AS total {FROM} {WHERE}"
            )))
            .bind(&pattern)
            .fetch_one()
            .await?;
        let rows = conn()?
            .query(AssertSqlSafe(format!(
                "SELECT p.id, p.name, p.friend_code, i.domain, p.share_stats, r.rating,
                   (SELECT count(*) FROM hub_duels d WHERE d.attacker = p.id OR d.defender = p.id)
                     AS duels,
                   (extract(epoch FROM p.created_at) * 1000)::bigint AS joined_ms
                 {FROM} LEFT JOIN hub_ratings r ON r.player_id = p.id
                 {WHERE}
                 ORDER BY p.id DESC LIMIT $2 OFFSET $3"
            )))
            .bind(&pattern)
            .bind(i64::from(PLAYERS_PER_PAGE))
            .bind(i64::from((page - 1) * PLAYERS_PER_PAGE))
            .fetch_all()
            .await?;
        let mut players = Vec::with_capacity(rows.len());
        for row in &rows {
            let rating: Option<i32> = row.try_get("rating")?;
            players.push(PlayerRow {
                id: from_db(row.try_get("id")?),
                name: row.try_get("name")?,
                friend_code: row.try_get("friend_code")?,
                server: row.try_get("domain")?,
                shares_stats: row.try_get("share_stats")?,
                rating: rating.map(i64::from),
                duels: from_db(row.try_get("duels")?),
                joined_at_ms: from_db(row.try_get("joined_ms")?),
            });
        }
        Ok(PlayerPage {
            players,
            total: from_db(total.try_get("total")?),
            page,
            per_page: PLAYERS_PER_PAGE,
        })
    }

    /// Opens ranked play now for a verified instance still in probation.
    /// `false` when there is no such instance.
    pub async fn hub_end_probation(&self, instance: u64) -> Result<bool> {
        let done = conn()?
            .query(
                "UPDATE hub_instances SET ranked_from = now()
                 WHERE id = $1 AND verified_at IS NOT NULL AND ranked_from > now()",
            )
            .bind(to_db(instance))
            .execute()
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
