//! Storage of battles and of how far each person got in each dungeon. The
//! rules are in [`crate::battle`]; a battle's state is kept as JSON.

use super::*;
use crate::protocol::battle::Outcome;

/// A battle as storage keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBattle {
    pub id: u64,
    pub kind: String,
    pub dungeon: String,
    pub floor: u32,
    pub turn: u32,
    /// JSON of [`crate::battle::BattleState`].
    pub state: String,
    /// JSON of the events of the last turn.
    pub events: String,
    pub outcome: Option<Outcome>,
    /// The chest a first clear gave, and its key.
    pub reward: Option<(u64, String)>,
}

/// A turn to store: the state after it, its events and, for a won battle,
/// the chest a first clear of the floor gives.
pub struct PlayedTurn<'a> {
    pub turn: u32,
    pub state: &'a str,
    pub events: &'a str,
    pub outcome: Option<Outcome>,
    pub reward: Option<&'a str>,
}

impl Repository {
    /// How many floors `user` cleared in each dungeon they entered.
    pub async fn dungeon_progress(&self, user: UserId) -> Result<Vec<(String, u32)>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query("SELECT dungeon, cleared FROM dungeon_progress WHERE user_id = $1")
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut out = Vec::new();
        for row in &rows {
            let cleared: i32 = row.try_get("cleared")?;
            out.push((
                row.try_get("dungeon")?,
                u32::try_from(cleared).unwrap_or_default(),
            ));
        }
        Ok(out)
    }

    /// The battle of `user` that is not finished, if any.
    pub async fn open_battle(&self, user: UserId) -> Result<Option<u64>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT id FROM battles WHERE user_id = $1 AND outcome IS NULL")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => Some(from_db(row.try_get("id")?)),
            None => None,
        })
    }

    /// Starts a battle with `state`. An unfinished battle of the person counts as fled.
    pub async fn start_battle(
        &self,
        user: UserId,
        kind: &str,
        dungeon: &str,
        floor: u32,
        state: &str,
    ) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        tx.query(
            "UPDATE battles SET outcome = 'fled', ended_at = now()
             WHERE user_id = $1 AND outcome IS NULL",
        )
        .bind(me)
        .execute()
        .await?;
        let row = tx
            .query(
                "INSERT INTO battles (user_id, kind, dungeon, floor, state)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            )
            .bind(me)
            .bind(kind)
            .bind(dungeon)
            .bind(i32::try_from(floor).unwrap_or(i32::MAX))
            .bind(state)
            .fetch_one()
            .await?;
        let id = from_db(row.try_get("id")?);
        tx.commit().await?;
        Ok(id)
    }

    /// A battle of `user`.
    pub async fn battle(&self, user: UserId, id: u64) -> Result<StoredBattle> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT b.id, b.kind, b.dungeon, b.floor, b.turn, b.state, b.events,
                        b.outcome, b.reward, c.key AS reward_key
                 FROM battles b LEFT JOIN chests c ON c.id = b.reward
                 WHERE b.id = $1 AND b.user_id = $2",
            )
            .bind(to_db(id))
            .bind(to_db(user.0))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchBattle)?;
        let floor: i32 = row.try_get("floor")?;
        let turn: i32 = row.try_get("turn")?;
        let outcome: Option<String> = row.try_get("outcome")?;
        let reward: Option<i64> = row.try_get("reward")?;
        let reward_key: Option<String> = row.try_get("reward_key")?;
        Ok(StoredBattle {
            id: from_db(row.try_get("id")?),
            kind: row.try_get("kind")?,
            dungeon: row.try_get("dungeon")?,
            floor: u32::try_from(floor).unwrap_or_default(),
            turn: u32::try_from(turn).unwrap_or_default(),
            state: row.try_get("state")?,
            events: row.try_get("events")?,
            outcome: outcome.as_deref().and_then(Outcome::parse),
            reward: reward.zip(reward_key).map(|(id, key)| (from_db(id), key)),
        })
    }

    /// Stores a played turn of an unfinished battle whose next turn is
    /// `played.turn`. Returns false, and changes nothing, when that turn was
    /// played already or the battle is over. A won first clear of the next
    /// floor of the dungeon raises the person's progress and gives the chest.
    pub async fn save_turn(&self, user: UserId, id: u64, played: PlayedTurn<'_>) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let row = tx
            .query(
                "UPDATE battles SET turn = turn + 1, state = $4, events = $5, outcome = $6,
                        ended_at = CASE WHEN $6::text IS NULL THEN NULL ELSE now() END
                 WHERE id = $1 AND user_id = $2 AND turn = $3 AND outcome IS NULL
                 RETURNING dungeon, floor",
            )
            .bind(to_db(id))
            .bind(me)
            .bind(i32::try_from(played.turn).unwrap_or(i32::MAX))
            .bind(played.state)
            .bind(played.events)
            .bind(played.outcome.map(Outcome::as_str))
            .fetch_optional()
            .await?;
        let Some(row) = row else {
            return Ok(false);
        };
        if played.outcome == Some(Outcome::Won) {
            let dungeon: String = row.try_get("dungeon")?;
            let floor: i32 = row.try_get("floor")?;
            // Only the first clear of the next floor counts.
            let raised = tx
                .query(
                    "INSERT INTO dungeon_progress (user_id, dungeon, cleared) VALUES ($1, $2, $3)
                     ON CONFLICT (user_id, dungeon) DO UPDATE SET cleared = EXCLUDED.cleared
                     WHERE dungeon_progress.cleared = EXCLUDED.cleared - 1",
                )
                .bind(me)
                .bind(&dungeon)
                .bind(floor)
                .execute()
                .await?;
            // A battle starts only on a cleared floor or the next one, so a
            // new row is always floor 1.
            let first = raised.rows_affected() > 0;
            if let (true, Some(key)) = (first, played.reward) {
                let chest = tx
                    .query("INSERT INTO chests (user_id, key) VALUES ($1, $2) RETURNING id")
                    .bind(me)
                    .bind(key)
                    .fetch_one()
                    .await?;
                let chest: i64 = chest.try_get("id")?;
                tx.query("UPDATE battles SET reward = $2 WHERE id = $1")
                    .bind(to_db(id))
                    .bind(chest)
                    .execute()
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(true)
    }

    /// Ends an unfinished battle as fled. A finished one does not change.
    pub async fn flee_battle(&self, user: UserId, id: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "UPDATE battles SET outcome = 'fled', ended_at = now(), events = '[]'
             WHERE id = $1 AND user_id = $2 AND outcome IS NULL",
        )
        .bind(to_db(id))
        .bind(to_db(user.0))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
