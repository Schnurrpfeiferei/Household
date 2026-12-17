//! Storage of self-reported stats, household leagues and seasons at the Hub
//! (#284).

use super::hub_pvp::{BoardRow, board_rows};
use super::*;
use crate::protocol::hub::{Board, LeagueResult, WeekStats};

/// A household's points in a week, with its members' public names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeagueEntry {
    pub household: u64,
    pub division: u32,
    pub name: String,
    pub points: u32,
}

/// What one household got at a week's close.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedHousehold {
    pub household: u64,
    pub division: u32,
    pub rank: u32,
    pub points: u32,
    pub moved: i32,
    /// Season points for each member who shared that week.
    pub season_points: u32,
}

fn int(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn count(row: &PgRow, name: &str) -> Result<u32> {
    let value: i64 = row.try_get(name)?;
    Ok(u32::try_from(value).unwrap_or_default())
}

/// A household's league points in a week, from its members' quests.
const HOUSEHOLD_POINTS: &str =
    "coalesce(sum(s.daily_quests * 10 + s.weekly_quests * 30), 0)::bigint";

impl Repository {
    /// The household of `instance` known there as `local_id`, made on first use.
    pub async fn hub_household(&self, instance: u64, local_id: u64) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_households (instance_id, local_id) VALUES ($1, $2)
                 ON CONFLICT (instance_id, local_id) DO UPDATE SET local_id = EXCLUDED.local_id
                 RETURNING id",
            )
            .bind(to_db(instance))
            .bind(to_db(local_id))
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    /// Saves a person's week. A later report of the same week replaces it.
    pub async fn hub_save_week(
        &self,
        player: u64,
        stats: &WeekStats,
        household: Option<u64>,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO hub_stats (player_id, week, tasks_done, meals_cooked, daily_quests,
               weekly_quests, household_id) VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (player_id, week) DO UPDATE SET tasks_done = EXCLUDED.tasks_done,
               meals_cooked = EXCLUDED.meals_cooked, daily_quests = EXCLUDED.daily_quests,
               weekly_quests = EXCLUDED.weekly_quests, household_id = EXCLUDED.household_id",
        )
        .bind(to_db(player))
        .bind(&stats.week)
        .bind(int(stats.tasks_done))
        .bind(int(stats.meals_cooked))
        .bind(int(stats.daily_quests))
        .bind(int(stats.weekly_quests))
        .bind(household.map(to_db))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// A board of a week's self-reported numbers, best first: only people
    /// who share them, of instances that are not banned.
    pub async fn hub_stat_board(
        &self,
        board: Board,
        week: &str,
        instance: Option<u64>,
    ) -> Result<Vec<BoardRow>> {
        let column = match board {
            Board::TasksDone => "s.tasks_done",
            Board::MealsCooked => "s.meals_cooked",
            Board::QuestsDone => "(s.daily_quests + s.weekly_quests)",
            Board::Pvp | Board::Season | Board::Raid => return Ok(Vec::new()),
        };
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT p.id, p.name, i.name AS instance, {column}::bigint AS value
                 FROM hub_stats s JOIN hub_players p ON p.id = s.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE s.week = $1 AND p.share_stats AND i.banned_at IS NULL
                   AND ($2::bigint IS NULL OR i.id = $2) AND {column} > 0
                 ORDER BY value DESC, p.id"
            )))
            .bind(week)
            .bind(instance.map(to_db))
            .fetch_all()
            .await?;
        board_rows(&rows)
    }

    /// Season points of a season, best first, of instances that are not banned.
    pub async fn hub_season_board(
        &self,
        season: &str,
        instance: Option<u64>,
    ) -> Result<Vec<BoardRow>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT p.id, p.name, i.name AS instance, sum(l.points)::bigint AS value
                 FROM hub_season_log l JOIN hub_players p ON p.id = l.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE l.season = $1 AND i.banned_at IS NULL
                   AND ($2::bigint IS NULL OR i.id = $2)
                 GROUP BY p.id, p.name, i.name ORDER BY value DESC, p.id",
            )
            .bind(season)
            .bind(instance.map(to_db))
            .fetch_all()
            .await?;
        board_rows(&rows)
    }

    /// Adds season points for one thing, once.
    pub async fn hub_add_season_points(
        &self,
        player: u64,
        season: &str,
        source: &str,
        reference: &str,
        points: u32,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO hub_season_log (player_id, season, source, ref, points)
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
        )
        .bind(to_db(player))
        .bind(season)
        .bind(source)
        .bind(reference)
        .bind(int(points))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn hub_season_points(&self, player: u64, season: &str) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT coalesce(sum(points), 0)::bigint AS n FROM hub_season_log
                 WHERE player_id = $1 AND season = $2",
            )
            .bind(to_db(player))
            .bind(season)
            .fetch_one()
            .await?;
        count(&row, "n")
    }

    pub async fn hub_season_claims(&self, player: u64, season: &str) -> Result<Vec<u32>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query("SELECT tier FROM hub_season_claims WHERE player_id = $1 AND season = $2")
            .bind(to_db(player))
            .bind(season)
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| {
                let tier: i32 = row.try_get("tier")?;
                Ok(u32::try_from(tier).unwrap_or_default())
            })
            .collect()
    }

    /// Claims a tier once. `false` when it was claimed before.
    pub async fn hub_claim_tier(&self, player: u64, season: &str, tier: u32) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "INSERT INTO hub_season_claims (player_id, season, tier) VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(player))
            .bind(season)
            .bind(int(tier))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// The household a person reported last, if any.
    pub async fn hub_household_of(&self, player: u64) -> Result<Option<u64>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT household_id FROM hub_stats WHERE player_id = $1
                 AND household_id IS NOT NULL ORDER BY week DESC LIMIT 1",
            )
            .bind(to_db(player))
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => row.try_get::<Option<i64>, _>("household_id")?.map(from_db),
            None => None,
        })
    }

    /// The households of a division that reported in `week`, oldest first,
    /// with their points and the public names of who shared.
    pub async fn hub_league_entries(&self, week: &str, division: u32) -> Result<Vec<LeagueEntry>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT h.id, h.division, {HOUSEHOLD_POINTS} AS points,
                   string_agg(p.name, ' & ' ORDER BY p.id) AS name
                 FROM hub_households h JOIN hub_stats s ON s.household_id = h.id
                 JOIN hub_players p ON p.id = s.player_id
                 JOIN hub_instances i ON i.id = h.instance_id
                 WHERE s.week = $1 AND h.division = $2 AND p.share_stats AND i.banned_at IS NULL
                 GROUP BY h.id, h.division ORDER BY h.id"
            )))
            .bind(week)
            .bind(int(division))
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| {
                let division: i32 = row.try_get("division")?;
                Ok(LeagueEntry {
                    household: from_db(row.try_get("id")?),
                    division: u32::try_from(division).unwrap_or_default(),
                    name: row.try_get("name")?,
                    points: count(row, "points")?,
                })
            })
            .collect()
    }

    pub async fn hub_household_division(&self, household: u64) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT division FROM hub_households WHERE id = $1")
            .bind(to_db(household))
            .fetch_one()
            .await?;
        let division: i32 = row.try_get("division")?;
        Ok(u32::try_from(division).unwrap_or_default())
    }

    /// Weeks before `current` with reports and no close yet, oldest first.
    pub async fn hub_open_weeks(&self, current: &str) -> Result<Vec<String>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT DISTINCT week FROM hub_stats WHERE week < $1
                 AND week NOT IN (SELECT week FROM hub_league_weeks) ORDER BY week",
            )
            .bind(current)
            .fetch_all()
            .await?;
        rows.iter().map(|row| Ok(row.try_get("week")?)).collect()
    }

    /// Stores a week's close: results, new divisions and season points for
    /// every member who shared. Closing a week twice does nothing.
    pub async fn hub_close_week(
        &self,
        week: &str,
        season: &str,
        closed: &[ClosedHousehold],
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let fresh = tx
            .query("INSERT INTO hub_league_weeks (week) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(week)
            .execute()
            .await?;
        if fresh.rows_affected() == 0 {
            return Ok(());
        }
        for c in closed {
            tx.query(
                "INSERT INTO hub_league_results (week, household_id, division, rank, points, moved)
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(week)
            .bind(to_db(c.household))
            .bind(int(c.division))
            .bind(int(c.rank))
            .bind(int(c.points))
            .bind(c.moved)
            .execute()
            .await?;
            tx.query(
                "UPDATE hub_households SET division = least(5, greatest(1, division - $2))
                 WHERE id = $1",
            )
            .bind(to_db(c.household))
            .bind(c.moved)
            .execute()
            .await?;
            if c.season_points > 0 {
                tx.query(
                    "INSERT INTO hub_season_log (player_id, season, source, ref, points)
                     SELECT s.player_id, $3, 'league', $1 || ':' || $2::text, $4
                     FROM hub_stats s JOIN hub_players p ON p.id = s.player_id
                     WHERE s.week = $1 AND s.household_id = $2 AND p.share_stats
                     ON CONFLICT DO NOTHING",
                )
                .bind(week)
                .bind(to_db(c.household))
                .bind(season)
                .bind(int(c.season_points))
                .execute()
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// How the household did in the last closed week.
    pub async fn hub_last_result(&self, household: u64) -> Result<Option<LeagueResult>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT week, division, rank, moved FROM hub_league_results
                 WHERE household_id = $1 ORDER BY week DESC LIMIT 1",
            )
            .bind(to_db(household))
            .fetch_optional()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let division: i32 = row.try_get("division")?;
        let rank: i32 = row.try_get("rank")?;
        Ok(Some(LeagueResult {
            week: row.try_get("week")?,
            division: u32::try_from(division).unwrap_or_default(),
            rank: u32::try_from(rank).unwrap_or_default(),
            moved: row.try_get("moved")?,
        }))
    }
}
