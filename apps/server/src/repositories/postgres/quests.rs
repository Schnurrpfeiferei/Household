//! Storage of daily quests, chests and the creatures a person owns.

use super::*;
use crate::protocol::quest::{
    Chest, Creature, OpenedChest, Quest, QuestKind, QuestsResponse, Rarity,
};
use crate::repositories::NewQuest;

fn quest(row: &PgRow) -> core::result::Result<Quest, laravel::db::sqlx::Error> {
    let chest: Option<i64> = row.try_get("chest_id")?;
    let goal: i32 = row.try_get("goal")?;
    let progress: i32 = row.try_get("progress")?;
    Ok(Quest {
        id: from_db(row.try_get("id")?),
        key: row.try_get("key")?,
        kind: row.try_get("kind")?,
        goal: u32::try_from(goal).unwrap_or_default(),
        progress: u32::try_from(progress).unwrap_or_default(),
        chest: row.try_get("chest")?,
        chest_id: chest.map(from_db),
    })
}

impl Repository {
    /// Stores the quests of `day` unless the person already has some for it.
    /// Two requests that race both succeed, and the first one wins.
    pub async fn ensure_quests(&self, user: UserId, day: &str, quests: &[NewQuest]) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        for q in quests {
            tx.query(
                "INSERT INTO quests (user_id, day, key, kind, goal, chest)
                 VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_id, day, key) DO NOTHING",
            )
            .bind(to_db(user.0))
            .bind(day)
            .bind(q.key)
            .bind(q.kind.as_str())
            .bind(i32::try_from(q.goal).unwrap_or(i32::MAX))
            .bind(q.chest)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn quests_on(&self, user: UserId, day: &str) -> Result<QuestsResponse> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT q.id, q.key, q.kind, q.goal, q.progress, q.chest, c.id AS chest_id
                 FROM quests q LEFT JOIN chests c ON c.quest_id = q.id
                 WHERE q.user_id = $1 AND q.day = $2 ORDER BY q.id",
            )
            .bind(to_db(user.0))
            .bind(day)
            .fetch_all()
            .await?;
        let quests = rows
            .iter()
            .map(quest)
            .collect::<core::result::Result<_, _>>()?;
        Ok(QuestsResponse {
            day: day.to_owned(),
            quests,
        })
    }

    /// Counts one thing (`reference`, such as a task id) towards the quests of
    /// `day` that ask for `kind`, and gives the chest of each quest that this
    /// completes. A thing counts once a day. Returns how many chests it earned.
    pub async fn record_quest_event(
        &self,
        user: UserId,
        day: &str,
        kind: QuestKind,
        reference: u64,
    ) -> Result<u32> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let counted = tx
            .query(
                "INSERT INTO quest_events (user_id, day, kind, ref) VALUES ($1, $2, $3, $4)
                 ON CONFLICT DO NOTHING",
            )
            .bind(me)
            .bind(day)
            .bind(kind.as_str())
            .bind(to_db(reference))
            .execute()
            .await?;
        if counted.rows_affected() == 0 {
            return Ok(0);
        }
        let done = tx
            .query(
                "UPDATE quests SET progress = progress + 1
                 WHERE user_id = $1 AND day = $2 AND kind = $3 AND progress < goal
                 RETURNING id, chest, (progress >= goal) AS complete",
            )
            .bind(me)
            .bind(day)
            .bind(kind.as_str())
            .fetch_all()
            .await?;
        let mut earned = 0;
        for row in done {
            if !row.try_get::<bool, _>("complete")? {
                continue;
            }
            let chest: String = row.try_get("chest")?;
            let given = tx
                .query(
                    "INSERT INTO chests (user_id, key, quest_id) VALUES ($1, $2, $3)
                     ON CONFLICT (quest_id) DO NOTHING",
                )
                .bind(me)
                .bind(chest)
                .bind(row.try_get::<i64, _>("id")?)
                .execute()
                .await?;
            earned += u32::try_from(given.rows_affected()).unwrap_or(0);
        }
        tx.commit().await?;
        Ok(earned)
    }

    /// The chests of `user` that were not opened yet, oldest first.
    pub async fn waiting_chests(&self, user: UserId) -> Result<Vec<Chest>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT id, key, (extract(epoch FROM earned_at) * 1000)::bigint AS earned_ms
                 FROM chests WHERE user_id = $1 AND opened_at IS NULL ORDER BY id",
            )
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| {
                Ok(Chest {
                    id: from_db(row.try_get("id")?),
                    key: row.try_get("key")?,
                    earned_at_ms: from_db(row.try_get("earned_ms")?),
                    season: None,
                })
            })
            .collect::<core::result::Result<_, laravel::db::sqlx::Error>>()
            .map_err(Into::into)
    }

    /// The kind of one of the person's chests, opened or not.
    pub async fn chest_key(&self, user: UserId, chest: u64) -> Result<String> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT key FROM chests WHERE id = $1 AND user_id = $2")
            .bind(to_db(chest))
            .bind(to_db(user.0))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchChest)?;
        Ok(row.try_get("key")?)
    }

    /// Opens a chest and puts `species` in the collection. A chest that was
    /// opened already gives what it gave then, and `species` is ignored, so a
    /// retry shows the same creature.
    pub async fn open_chest(
        &self,
        user: UserId,
        chest: u64,
        species: &str,
        rarity: Rarity,
    ) -> Result<OpenedChest> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let row = tx
            .query(
                "SELECT key, opened_at IS NOT NULL AS opened, species, rarity, was_new
                 FROM chests WHERE id = $1 AND user_id = $2 FOR UPDATE",
            )
            .bind(to_db(chest))
            .bind(me)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchChest)?;
        let key: String = row.try_get("key")?;
        let (species, rarity, is_new) = if row.try_get::<bool, _>("opened")? {
            let rarity: String = row.try_get("rarity")?;
            (
                row.try_get::<String, _>("species")?,
                Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                row.try_get::<bool, _>("was_new")?,
            )
        } else {
            let owned = tx
                .query(
                    "INSERT INTO creatures (user_id, species, rarity, count) VALUES ($1, $2, $3, 1)
                     ON CONFLICT (user_id, species) DO UPDATE SET count = creatures.count + 1
                     RETURNING count",
                )
                .bind(me)
                .bind(species)
                .bind(rarity.as_str())
                .fetch_one()
                .await?;
            let count: i32 = owned.try_get("count")?;
            let is_new = count == 1;
            tx.query(
                "UPDATE chests SET opened_at = now(), species = $2, rarity = $3, was_new = $4
                 WHERE id = $1",
            )
            .bind(to_db(chest))
            .bind(species)
            .bind(rarity.as_str())
            .bind(is_new)
            .execute()
            .await?;
            (species.to_owned(), rarity, is_new)
        };
        let count: i32 = tx
            .query("SELECT count FROM creatures WHERE user_id = $1 AND species = $2")
            .bind(me)
            .bind(&species)
            .fetch_one()
            .await?
            .try_get("count")?;
        tx.commit().await?;
        Ok(OpenedChest {
            chest,
            chest_key: key,
            species,
            rarity,
            season: None,
            is_new,
            count: u32::try_from(count).unwrap_or_default(),
        })
    }

    /// The creatures a person owns.
    pub async fn owned_creatures(&self, user: UserId) -> Result<Vec<Creature>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT species, rarity, count, (extract(epoch FROM first_at) * 1000)::bigint AS first_ms
                 FROM creatures WHERE user_id = $1 ORDER BY first_at, species",
            )
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut out = Vec::new();
        for row in &rows {
            let rarity: String = row.try_get("rarity")?;
            let count: i32 = row.try_get("count")?;
            out.push(Creature {
                species: row.try_get("species")?,
                rarity: Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                count: u32::try_from(count).unwrap_or_default(),
                season: None,
                first_at_ms: Some(from_db(row.try_get("first_ms")?)),
            });
        }
        Ok(out)
    }
}
