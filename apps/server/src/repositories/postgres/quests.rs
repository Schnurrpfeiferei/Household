//! Storage of daily quests, chests and the creatures a person owns.

use super::*;
use crate::protocol::quest::{
    Chest, Creature, OpenedChest, Quest, QuestKind, QuestsResponse, Rarity,
};
use crate::quests::{CATALOG, add_experience, week_of};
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

/// A quest that an event just completed.
struct Completed {
    id: i64,
    chest: String,
    period: String,
}

/// Counts one more of `kind` towards the open daily quests of `day` and the
/// weekly ones of the week starting on `monday`, and the catch-all quests when
/// `any` is set. Returns the quests this completed.
async fn advance(
    tx: &mut Transaction<'static, Postgres>,
    me: i64,
    day: &str,
    monday: &str,
    kind: &str,
    any: bool,
) -> Result<Vec<Completed>> {
    let rows = tx
        .query(
            "UPDATE quests SET progress = progress + 1
             WHERE user_id = $1
               AND ((period = 'day' AND day = $2) OR (period = 'week' AND day = $3))
               AND (kind = $4 OR ($5 AND kind = 'any_activity'))
               AND progress < goal
             RETURNING id, chest, period, (progress >= goal) AS complete",
        )
        .bind(me)
        .bind(day)
        .bind(monday)
        .bind(kind)
        .bind(any)
        .fetch_all()
        .await?;
    let mut out = Vec::new();
    for row in rows {
        if row.try_get::<bool, _>("complete")? {
            out.push(Completed {
                id: row.try_get("id")?,
                chest: row.try_get("chest")?,
                period: row.try_get("period")?,
            });
        }
    }
    Ok(out)
}

/// Gives the chest of each completed quest, and the companion its experience
/// once per chest. Returns how many chests were given.
async fn reward(
    tx: &mut Transaction<'static, Postgres>,
    me: i64,
    done: &[Completed],
) -> Result<u32> {
    let mut earned = 0;
    for quest in done {
        let given = tx
            .query(
                "INSERT INTO chests (user_id, key, quest_id) VALUES ($1, $2, $3)
                 ON CONFLICT (quest_id) DO NOTHING",
            )
            .bind(me)
            .bind(&quest.chest)
            .bind(quest.id)
            .execute()
            .await?;
        let new = u32::try_from(given.rows_affected()).unwrap_or(0);
        earned += new;
        // The quest's chest was just given for the first time, so the
        // companion gets its experience once. A retry gets here no more.
        if new > 0 {
            let xp = CATALOG
                .chest(&quest.chest)
                .map_or(0, |c| c.companion_experience);
            give_companion_experience(tx, me, xp).await?;
        }
    }
    Ok(earned)
}

impl Repository {
    /// Stores the quests of `day` unless the person already has some for it.
    /// Two requests that race both succeed, and the first one wins.
    pub async fn ensure_quests(&self, user: UserId, day: &str, quests: &[NewQuest]) -> Result<()> {
        self.insert_quests(user, day, "day", quests).await
    }

    /// Stores the weekly quests of the week that starts on `monday`, the same
    /// way as [`Self::ensure_quests`].
    pub async fn ensure_week_quests(
        &self,
        user: UserId,
        monday: &str,
        quests: &[NewQuest],
    ) -> Result<()> {
        self.insert_quests(user, monday, "week", quests).await
    }

    async fn insert_quests(
        &self,
        user: UserId,
        day: &str,
        period: &str,
        quests: &[NewQuest],
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        for q in quests {
            tx.query(
                "INSERT INTO quests (user_id, day, key, kind, goal, chest, period)
                 VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (user_id, day, key) DO NOTHING",
            )
            .bind(to_db(user.0))
            .bind(day)
            .bind(q.key)
            .bind(q.kind.as_str())
            .bind(i32::try_from(q.goal).unwrap_or(i32::MAX))
            .bind(q.chest)
            .bind(period)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The daily quests of `day`, and the weekly ones of its week.
    pub async fn quests_on(&self, user: UserId, day: &str) -> Result<QuestsResponse> {
        let (monday, sunday) = week_of(day).unwrap_or_default();
        Ok(QuestsResponse {
            day: day.to_owned(),
            quests: self.quests_of(user, day, "day").await?,
            weekly: self.quests_of(user, &monday, "week").await?,
            week_ends: sunday,
        })
    }

    async fn quests_of(&self, user: UserId, day: &str, period: &str) -> Result<Vec<Quest>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT q.id, q.key, q.kind, q.goal, q.progress, q.chest, c.id AS chest_id
                 FROM quests q LEFT JOIN chests c ON c.quest_id = q.id
                 WHERE q.user_id = $1 AND q.day = $2 AND q.period = $3 ORDER BY q.id",
            )
            .bind(to_db(user.0))
            .bind(day)
            .bind(period)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(quest)
            .collect::<core::result::Result<_, _>>()?)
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
        let monday = week_of(day).map(|(monday, _)| monday).unwrap_or_default();
        let done = advance(&mut tx, me, day, &monday, kind.as_str(), true).await?;
        let mut earned = reward(&mut tx, me, &done).await?;
        // The last daily quest of the day just got done: a cleared day counts
        // for the week, once.
        if done.iter().any(|d| d.period == "day") {
            let open: i64 = tx
                .query(
                    "SELECT count(*) AS open FROM quests
                     WHERE user_id = $1 AND day = $2 AND period = 'day' AND progress < goal",
                )
                .bind(me)
                .bind(day)
                .fetch_one()
                .await?
                .try_get("open")?;
            let cleared = QuestKind::DailiesCleared.as_str();
            if open == 0 {
                let first = tx
                    .query(
                        "INSERT INTO quest_events (user_id, day, kind, ref) VALUES ($1, $2, $3, 0)
                         ON CONFLICT DO NOTHING",
                    )
                    .bind(me)
                    .bind(day)
                    .bind(cleared)
                    .execute()
                    .await?;
                if first.rows_affected() > 0 {
                    let done = advance(&mut tx, me, day, &monday, cleared, false).await?;
                    earned += reward(&mut tx, me, &done).await?;
                }
            }
        }
        tx.commit().await?;
        Ok(earned)
    }

    /// The kinds of what `user` did on `since` (a day written `YYYY-MM-DD`)
    /// or later, as stored: a newer kind an older server does not know is
    /// left to the caller.
    pub async fn quest_kinds_since(&self, user: UserId, since: &str) -> Result<Vec<String>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query("SELECT DISTINCT kind FROM quest_events WHERE user_id = $1 AND day >= $2")
            .bind(to_db(user.0))
            .bind(since)
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| row.try_get::<String, _>("kind"))
            .collect::<core::result::Result<_, _>>()
            .map_err(Into::into)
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
                    drops: String::new(),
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
                "SELECT key, opened_at IS NOT NULL AS opened, species, rarity, was_new,
                        xp_gained, levels_gained, level_after
                 FROM chests WHERE id = $1 AND user_id = $2 FOR UPDATE",
            )
            .bind(to_db(chest))
            .bind(me)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchChest)?;
        let key: String = row.try_get("key")?;
        let (species, rarity, is_new, (gained, levels, level)) = if row
            .try_get::<bool, _>("opened")?
        {
            let rarity: String = row.try_get("rarity")?;
            let part = |name: &str| -> core::result::Result<u32, laravel::db::sqlx::Error> {
                Ok(u32::try_from(row.try_get::<i32, _>(name)?).unwrap_or(0))
            };
            (
                row.try_get::<String, _>("species")?,
                Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                row.try_get::<bool, _>("was_new")?,
                (
                    part("xp_gained")?,
                    part("levels_gained")?,
                    part("level_after")?,
                ),
            )
        } else {
            let owned = tx
                .query(
                    "INSERT INTO creatures (user_id, species, rarity, count) VALUES ($1, $2, $3, 1)
                     ON CONFLICT (user_id, species) DO UPDATE SET count = creatures.count + 1
                     RETURNING count, level, experience",
                )
                .bind(me)
                .bind(species)
                .bind(rarity.as_str())
                .fetch_one()
                .await?;
            let count: i32 = owned.try_get("count")?;
            let is_new = count == 1;
            // A duplicate makes its species stronger; the first one does not.
            let before = level_of(&owned)?;
            let progress = if is_new {
                add_experience(before, 0, 0)
            } else {
                let experience: i32 = owned.try_get("experience")?;
                let gain = crate::quests::duplicate_experience(rarity);
                add_experience(before, u32::try_from(experience).unwrap_or(0), gain)
            };
            tx.query("UPDATE creatures SET level = $3, experience = $4 WHERE user_id = $1 AND species = $2")
                .bind(me)
                .bind(species)
                .bind(to_i32(progress.level))
                .bind(to_i32(progress.experience))
                .execute()
                .await?;
            tx.query(
                "UPDATE chests SET opened_at = now(), species = $2, rarity = $3, was_new = $4,
                        xp_gained = $5, levels_gained = $6, level_after = $7
                 WHERE id = $1",
            )
            .bind(to_db(chest))
            .bind(species)
            .bind(rarity.as_str())
            .bind(is_new)
            .bind(to_i32(progress.gained))
            .bind(to_i32(progress.level - before))
            .bind(to_i32(progress.level))
            .execute()
            .await?;
            (
                species.to_owned(),
                rarity,
                is_new,
                (progress.gained, progress.level - before, progress.level),
            )
        };
        let now = tx
            .query("SELECT count, experience FROM creatures WHERE user_id = $1 AND species = $2")
            .bind(me)
            .bind(&species)
            .fetch_one()
            .await?;
        let count: i32 = now.try_get("count")?;
        let experience: i32 = now.try_get("experience")?;
        tx.commit().await?;
        Ok(OpenedChest {
            chest,
            chest_key: key,
            kind: String::new(),
            species,
            rarity,
            element: String::new(),
            season: None,
            is_new,
            count: u32::try_from(count).unwrap_or_default(),
            experience_gained: gained,
            level,
            leveled_up: levels > 0,
            experience: u32::try_from(experience).unwrap_or_default(),
            next_level_experience: None,
            item: None,
            slot: None,
        })
    }

    /// The creatures a person owns.
    pub async fn owned_creatures(&self, user: UserId) -> Result<Vec<Creature>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT c.species, c.rarity, c.count, c.level, c.experience,
                        c.bonus_health, c.bonus_attack, c.bonus_defense, c.bonus_speed,
                        (extract(epoch FROM c.first_at) * 1000)::bigint AS first_ms,
                        (p.species IS NOT NULL) AS companion
                 FROM creatures c LEFT JOIN companions p
                   ON p.user_id = c.user_id AND p.species = c.species
                 WHERE c.user_id = $1 ORDER BY c.first_at, c.species",
            )
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut out = Vec::new();
        for row in &rows {
            let rarity: String = row.try_get("rarity")?;
            let count: i32 = row.try_get("count")?;
            let experience: i32 = row.try_get("experience")?;
            out.push(Creature {
                species: row.try_get("species")?,
                rarity: Rarity::parse(&rarity).unwrap_or(Rarity::Common),
                element: String::new(),
                count: u32::try_from(count).unwrap_or_default(),
                season: None,
                first_at_ms: Some(from_db(row.try_get("first_ms")?)),
                level: level_of(row)?,
                experience: u32::try_from(experience).unwrap_or_default(),
                next_level_experience: None,
                stats: Default::default(),
                bonus: crate::protocol::quest::Stats {
                    health: bonus(row, "bonus_health")?,
                    attack: bonus(row, "bonus_attack")?,
                    defense: bonus(row, "bonus_defense")?,
                    speed: bonus(row, "bonus_speed")?,
                },
                companion: row.try_get("companion")?,
            });
        }
        Ok(out)
    }

    /// Makes `species` the companion of `user`, or none for `None`. Only a
    /// species the person owns can be picked.
    pub async fn set_companion(&self, user: UserId, species: Option<&str>) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let Some(species) = species else {
            tx.query("DELETE FROM companions WHERE user_id = $1")
                .bind(me)
                .execute()
                .await?;
            tx.commit().await?;
            return Ok(());
        };
        let owned = tx
            .query(
                "SELECT 1 AS one FROM creatures WHERE user_id = $1 AND species = $2 AND count > 0",
            )
            .bind(me)
            .bind(species)
            .fetch_optional()
            .await?;
        if owned.is_none() {
            return Err(StoreError::NoSuchCreature);
        }
        tx.query(
            "INSERT INTO companions (user_id, species) VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET species = EXCLUDED.species",
        )
        .bind(me)
        .bind(species)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

fn bonus(row: &PgRow, column: &str) -> core::result::Result<u32, laravel::db::sqlx::Error> {
    let value: i32 = row.try_get(column)?;
    Ok(u32::try_from(value).unwrap_or_default())
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn level_of(row: &PgRow) -> core::result::Result<u32, laravel::db::sqlx::Error> {
    let level: i32 = row.try_get("level")?;
    Ok(u32::try_from(level).unwrap_or(1).max(1))
}

/// Gives the companion of `user`, if there is one, `experience`.
async fn give_companion_experience(
    tx: &mut Transaction<'static, Postgres>,
    user: i64,
    experience: u32,
) -> Result<()> {
    if experience == 0 {
        return Ok(());
    }
    let row = tx
        .query(
            "SELECT c.species, c.level, c.experience FROM companions p
             JOIN creatures c ON c.user_id = p.user_id AND c.species = p.species
             WHERE p.user_id = $1 FOR UPDATE OF c",
        )
        .bind(user)
        .fetch_optional()
        .await?;
    let Some(row) = row else { return Ok(()) };
    let have: i32 = row.try_get("experience")?;
    let progress = add_experience(
        level_of(&row)?,
        u32::try_from(have).unwrap_or(0),
        experience,
    );
    tx.query(
        "UPDATE creatures SET level = $3, experience = $4 WHERE user_id = $1 AND species = $2",
    )
    .bind(user)
    .bind(row.try_get::<String, _>("species")?)
    .bind(to_i32(progress.level))
    .bind(to_i32(progress.experience))
    .execute()
    .await?;
    Ok(())
}
