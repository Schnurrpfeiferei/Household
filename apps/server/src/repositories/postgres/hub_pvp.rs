//! Storage of async PvP at the Hub (#283): teams, ratings and duels.

use super::*;
use crate::protocol::battle::{BattleEvent, Fighter, Outcome};
use crate::protocol::hub::{START_RATING, SnapshotCreature};

/// Instances whose people count on verified boards: verified, out of
/// probation and not banned. `i` is `hub_instances`.
pub(super) const RANKED_INSTANCE: &str = "i.banned_at IS NULL AND i.verified_at IS NOT NULL
    AND (i.local OR i.verified_at <= now() - interval '7 days')";

/// A saved team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTeam {
    pub team: Vec<SnapshotCreature>,
    pub collection_experience: u64,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rating {
    pub rating: i32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
}

/// A duel to store, from the attacker's side.
#[derive(Debug, Clone)]
pub struct NewDuel<'a> {
    pub attacker: u64,
    pub defender: u64,
    pub outcome: Outcome,
    pub ranked: bool,
    pub attacker_change: i32,
    pub defender_change: i32,
    pub you: &'a [Fighter],
    pub foe: &'a [Fighter],
    pub events: &'a [BattleEvent],
}

/// A stored duel, from the attacker's side, with both players' names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDuel {
    pub id: u64,
    pub at_ms: u64,
    pub attacker: u64,
    pub defender: u64,
    pub attacker_name: String,
    pub attacker_instance: String,
    pub defender_name: String,
    pub defender_instance: String,
    pub outcome: Outcome,
    pub ranked: bool,
    pub attacker_change: i32,
    pub defender_change: i32,
    pub you: Vec<Fighter>,
    pub foe: Vec<Fighter>,
    pub events: Vec<BattleEvent>,
}

/// A player on a board, best first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRow {
    pub player: u64,
    pub name: String,
    pub instance: String,
    pub value: i64,
}

const DUEL_COLUMNS: &str = "d.id, (extract(epoch FROM d.at) * 1000)::bigint AS at_ms,
    d.attacker, d.defender, a.name AS attacker_name, ai.name AS attacker_instance,
    b.name AS defender_name, bi.name AS defender_instance, d.outcome, d.ranked,
    d.attacker_change, d.defender_change, d.you, d.foe, d.events
    FROM hub_duels d
    JOIN hub_players a ON a.id = d.attacker JOIN hub_instances ai ON ai.id = a.instance_id
    JOIN hub_players b ON b.id = d.defender JOIN hub_instances bi ON bi.id = b.instance_id";

fn duel(row: &PgRow) -> Result<StoredDuel> {
    let outcome: String = row.try_get("outcome")?;
    let you: String = row.try_get("you")?;
    let foe: String = row.try_get("foe")?;
    let events: String = row.try_get("events")?;
    Ok(StoredDuel {
        id: from_db(row.try_get("id")?),
        at_ms: from_db(row.try_get("at_ms")?),
        attacker: from_db(row.try_get("attacker")?),
        defender: from_db(row.try_get("defender")?),
        attacker_name: row.try_get("attacker_name")?,
        attacker_instance: row.try_get("attacker_instance")?,
        defender_name: row.try_get("defender_name")?,
        defender_instance: row.try_get("defender_instance")?,
        outcome: Outcome::parse(&outcome).unwrap_or(Outcome::Draw),
        ranked: row.try_get("ranked")?,
        attacker_change: row.try_get("attacker_change")?,
        defender_change: row.try_get("defender_change")?,
        you: serde_json::from_str(&you).unwrap_or_default(),
        foe: serde_json::from_str(&foe).unwrap_or_default(),
        events: serde_json::from_str(&events).unwrap_or_default(),
    })
}

fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "[]".to_owned())
}

impl Repository {
    pub async fn hub_team(&self, player: u64) -> Result<Option<StoredTeam>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT team, collection_experience,
                   (extract(epoch FROM updated_at) * 1000)::bigint AS updated_ms
                 FROM hub_teams WHERE player_id = $1",
            )
            .bind(to_db(player))
            .fetch_optional()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let team: String = row.try_get("team")?;
        Ok(Some(StoredTeam {
            team: serde_json::from_str(&team).unwrap_or_default(),
            collection_experience: from_db(row.try_get("collection_experience")?),
            updated_at_ms: from_db(row.try_get("updated_ms")?),
        }))
    }

    pub async fn hub_save_team(
        &self,
        player: u64,
        team: &[SnapshotCreature],
        collection_experience: u64,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO hub_teams (player_id, team, collection_experience) VALUES ($1, $2, $3)
             ON CONFLICT (player_id) DO UPDATE SET team = EXCLUDED.team,
               collection_experience = EXCLUDED.collection_experience, updated_at = now()",
        )
        .bind(to_db(player))
        .bind(json(&team))
        .bind(to_db(collection_experience))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn hub_rating(&self, player: u64) -> Result<Rating> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT rating, wins, losses, draws FROM hub_ratings WHERE player_id = $1")
            .bind(to_db(player))
            .fetch_optional()
            .await?;
        let Some(row) = row else {
            return Ok(Rating {
                rating: START_RATING,
                wins: 0,
                losses: 0,
                draws: 0,
            });
        };
        let count = |name: &str| -> Result<u32> {
            let n: i32 = row.try_get(name)?;
            Ok(u32::try_from(n).unwrap_or_default())
        };
        Ok(Rating {
            rating: row.try_get("rating")?,
            wins: count("wins")?,
            losses: count("losses")?,
            draws: count("draws")?,
        })
    }

    /// Duels `player` started since the start of the UTC day.
    pub async fn hub_duels_today(&self, player: u64) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT count(*) AS n FROM hub_duels WHERE attacker = $1
                 AND at >= (date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC')",
            )
            .bind(to_db(player))
            .fetch_one()
            .await?;
        let n: i64 = row.try_get("n")?;
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }

    /// Up to five players with a team whose rating is nearest `rating`, not
    /// `player` and not of a banned instance.
    pub async fn hub_opponents(&self, player: u64, rating: i32) -> Result<Vec<u64>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT t.player_id FROM hub_teams t
                 JOIN hub_players p ON p.id = t.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 LEFT JOIN hub_ratings r ON r.player_id = t.player_id
                 WHERE t.player_id <> $1 AND i.banned_at IS NULL
                 ORDER BY abs(coalesce(r.rating, $2) - $2), t.player_id LIMIT 5",
            )
            .bind(to_db(player))
            .bind(rating)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| row.try_get::<i64, _>("player_id").map(from_db))
            .collect::<core::result::Result<_, _>>()?)
    }

    /// Stores a duel and, when it is ranked, moves both ratings.
    pub async fn hub_record_duel(&self, new: NewDuel<'_>) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_duels (attacker, defender, outcome, ranked, attacker_change,
                   defender_change, you, foe, events)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
            )
            .bind(to_db(new.attacker))
            .bind(to_db(new.defender))
            .bind(new.outcome.as_str())
            .bind(new.ranked)
            .bind(new.attacker_change)
            .bind(new.defender_change)
            .bind(json(&new.you))
            .bind(json(&new.foe))
            .bind(json(&new.events))
            .fetch_one()
            .await?;
        if new.ranked {
            let (a_win, a_loss, draw) = match new.outcome {
                Outcome::Won => (1, 0, 0),
                Outcome::Lost | Outcome::Fled => (0, 1, 0),
                Outcome::Draw => (0, 0, 1),
            };
            for (player, change, wins, losses) in [
                (new.attacker, new.attacker_change, a_win, a_loss),
                (new.defender, new.defender_change, a_loss, a_win),
            ] {
                tx.query(
                    "INSERT INTO hub_ratings (player_id, rating, wins, losses, draws)
                     VALUES ($1, $2 + $3, $4, $5, $6)
                     ON CONFLICT (player_id) DO UPDATE SET rating = hub_ratings.rating + $3,
                       wins = hub_ratings.wins + $4, losses = hub_ratings.losses + $5,
                       draws = hub_ratings.draws + $6",
                )
                .bind(to_db(player))
                .bind(START_RATING)
                .bind(change)
                .bind(wins)
                .bind(losses)
                .bind(draw)
                .execute()
                .await?;
            }
        }
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    pub async fn hub_duel(&self, id: u64) -> Result<Option<StoredDuel>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {DUEL_COLUMNS} WHERE d.id = $1"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        row.as_ref().map(duel).transpose()
    }

    /// The newest duels `player` fought, either side.
    pub async fn hub_recent_duels(&self, player: u64, limit: u32) -> Result<Vec<StoredDuel>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {DUEL_COLUMNS} WHERE d.attacker = $1 OR d.defender = $1
                 ORDER BY d.id DESC LIMIT $2"
            )))
            .bind(to_db(player))
            .bind(i64::from(limit))
            .fetch_all()
            .await?;
        rows.iter().map(duel).collect()
    }

    /// The PvP board: players of ranked instances with a rating, best first.
    /// `instance` keeps only that instance's.
    pub async fn hub_pvp_board(&self, instance: Option<u64>) -> Result<Vec<BoardRow>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT p.id, p.name, i.name AS instance, r.rating::bigint AS value
                 FROM hub_ratings r JOIN hub_players p ON p.id = r.player_id
                 JOIN hub_instances i ON i.id = p.instance_id
                 WHERE {RANKED_INSTANCE} AND ($1::bigint IS NULL OR i.id = $1)
                 ORDER BY r.rating DESC, p.id"
            )))
            .bind(instance.map(to_db))
            .fetch_all()
            .await?;
        board_rows(&rows)
    }

    /// A player by their id at the Hub.
    pub async fn hub_player(&self, id: u64) -> Result<Option<super::HubPlayer>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT id, instance_id, local_user, name, friend_code FROM hub_players
                 WHERE id = $1",
            )
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(super::online::hub_player).transpose()?)
    }
}

pub(super) fn board_rows(rows: &[PgRow]) -> Result<Vec<BoardRow>> {
    rows.iter()
        .map(|row| {
            Ok(BoardRow {
                player: from_db(row.try_get("id")?),
                name: row.try_get("name")?,
                instance: row.try_get("instance")?,
                value: row.try_get("value")?,
            })
        })
        .collect()
}
