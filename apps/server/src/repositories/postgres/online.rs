//! Storage of the Hub connection (#282): the instance's side (its connection
//! and who opted in) and the Hub's list of players.

use super::*;

/// The instance's connection to a Hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredConnection {
    /// Empty when the server is its own Hub.
    pub url: String,
    pub instance_id: u64,
    pub challenge: String,
}

/// A person of this instance who opted in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnlinePerson {
    pub user: UserId,
    pub public_name: String,
    pub share_stats: bool,
    pub hub_player: u64,
    pub friend_code: String,
}

/// A person at the Hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubPlayer {
    pub id: u64,
    pub instance_id: u64,
    pub local_user: u64,
    pub name: String,
    pub friend_code: String,
}

fn person(row: &PgRow) -> core::result::Result<OnlinePerson, laravel::db::sqlx::Error> {
    Ok(OnlinePerson {
        user: UserId(from_db(row.try_get("user_id")?)),
        public_name: row.try_get("public_name")?,
        share_stats: row.try_get("share_stats")?,
        hub_player: from_db(row.try_get("hub_player")?),
        friend_code: row.try_get("friend_code")?,
    })
}

pub(super) fn hub_player(row: &PgRow) -> core::result::Result<HubPlayer, laravel::db::sqlx::Error> {
    Ok(HubPlayer {
        id: from_db(row.try_get("id")?),
        instance_id: from_db(row.try_get("instance_id")?),
        local_user: from_db(row.try_get("local_user")?),
        name: row.try_get("name")?,
        friend_code: row.try_get("friend_code")?,
    })
}

impl Repository {
    pub async fn online_connection(&self) -> Result<Option<StoredConnection>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT url, instance_id, challenge FROM online_connection WHERE id = 1")
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => Some(StoredConnection {
                url: row.try_get("url")?,
                instance_id: from_db(row.try_get("instance_id")?),
                challenge: row.try_get("challenge")?,
            }),
            None => None,
        })
    }

    pub async fn set_online_connection(&self, connection: &StoredConnection) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO online_connection (id, url, instance_id, challenge) VALUES (1, $1, $2, $3)
             ON CONFLICT (id) DO UPDATE SET url = EXCLUDED.url,
               instance_id = EXCLUDED.instance_id, challenge = EXCLUDED.challenge,
               connected_at = now()",
        )
        .bind(&connection.url)
        .bind(to_db(connection.instance_id))
        .bind(&connection.challenge)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ends the connection. The people who opted in are forgotten too: at
    /// another Hub they would be other players.
    pub async fn clear_online_connection(&self) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("DELETE FROM online_connection").execute().await?;
        tx.query("DELETE FROM online_people").execute().await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn online_person(&self, user: UserId) -> Result<Option<OnlinePerson>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT user_id, public_name, share_stats, hub_player, friend_code
                 FROM online_people WHERE user_id = $1",
            )
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(person).transpose()?)
    }

    pub async fn set_online_person(&self, person: &OnlinePerson) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO online_people (user_id, public_name, share_stats, hub_player, friend_code)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (user_id) DO UPDATE SET public_name = EXCLUDED.public_name,
               share_stats = EXCLUDED.share_stats, hub_player = EXCLUDED.hub_player,
               friend_code = EXCLUDED.friend_code",
        )
        .bind(to_db(person.user.0))
        .bind(&person.public_name)
        .bind(person.share_stats)
        .bind(to_db(person.hub_player))
        .bind(&person.friend_code)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn remove_online_person(&self, user: UserId) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("DELETE FROM online_people WHERE user_id = $1")
            .bind(to_db(user.0))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Links a person of `instance` to the Hub, or renames them. A new player
    /// gets `friend_code`. Not sharing numbers any more forgets them.
    pub async fn hub_link_player(
        &self,
        instance: u64,
        local_user: u64,
        name: &str,
        friend_code: &str,
        share_stats: bool,
    ) -> Result<HubPlayer> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_players (instance_id, local_user, name, friend_code, share_stats)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (instance_id, local_user) DO UPDATE SET name = EXCLUDED.name,
                   share_stats = EXCLUDED.share_stats
                 RETURNING id, instance_id, local_user, name, friend_code",
            )
            .bind(to_db(instance))
            .bind(to_db(local_user))
            .bind(name)
            .bind(friend_code)
            .bind(share_stats)
            .fetch_one()
            .await?;
        let player = hub_player(&row)?;
        if !share_stats {
            // Numbers someone no longer shares are forgotten.
            tx.query("DELETE FROM hub_stats WHERE player_id = $1")
                .bind(to_db(player.id))
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(player)
    }

    /// A person of `instance` at the Hub.
    pub async fn hub_player_of(&self, instance: u64, local_user: u64) -> Result<Option<HubPlayer>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT id, instance_id, local_user, name, friend_code FROM hub_players
                 WHERE instance_id = $1 AND local_user = $2",
            )
            .bind(to_db(instance))
            .bind(to_db(local_user))
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(hub_player).transpose()?)
    }

    /// Forgets a person at the Hub, and with them everything kept about them.
    pub async fn hub_remove_player(&self, instance: u64, local_user: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("DELETE FROM hub_players WHERE instance_id = $1 AND local_user = $2")
            .bind(to_db(instance))
            .bind(to_db(local_user))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

impl Repository {
    /// The species a person picked for their duel team.
    pub async fn online_team(&self, user: UserId) -> Result<Vec<String>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT team FROM online_people WHERE user_id = $1")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        let Some(row) = row else {
            return Ok(Vec::new());
        };
        let team: String = row.try_get("team")?;
        Ok(serde_json::from_str(&team).unwrap_or_default())
    }

    pub async fn set_online_team(&self, user: UserId, species: &[String]) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("UPDATE online_people SET team = $2 WHERE user_id = $1")
            .bind(to_db(user.0))
            .bind(serde_json::to_string(species).unwrap_or_else(|_| "[]".to_owned()))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// What a person did in a week, from their own records (#284).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeekCounts {
    pub tasks_done: u32,
    pub meals_cooked: u32,
    pub daily_quests: u32,
    pub weekly_quests: u32,
}

impl Repository {
    /// Counts the week from `monday` to `sunday` of `user`: tasks and
    /// routines done, meals cooked, and daily and weekly quests done.
    pub async fn week_counts(
        &self,
        user: UserId,
        monday: &str,
        sunday: &str,
    ) -> Result<WeekCounts> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT
                   (SELECT count(*) FROM quest_events WHERE user_id = $1 AND day BETWEEN $2 AND $3
                      AND kind IN ('task_done', 'routine_done')) AS tasks,
                   (SELECT count(*) FROM quest_events WHERE user_id = $1 AND day BETWEEN $2 AND $3
                      AND kind = 'meal_cooked') AS meals,
                   (SELECT count(*) FROM quests WHERE user_id = $1 AND period = 'day'
                      AND day BETWEEN $2 AND $3 AND progress >= goal) AS dailies,
                   (SELECT count(*) FROM quests WHERE user_id = $1 AND period = 'week'
                      AND day = $2 AND progress >= goal) AS weeklies",
            )
            .bind(to_db(user.0))
            .bind(monday)
            .bind(sunday)
            .fetch_one()
            .await?;
        let n = |name: &str| -> Result<u32> {
            let v: i64 = row.try_get(name)?;
            Ok(u32::try_from(v).unwrap_or(u32::MAX))
        };
        Ok(WeekCounts {
            tasks_done: n("tasks")?,
            meals_cooked: n("meals")?,
            daily_quests: n("dailies")?,
            weekly_quests: n("weeklies")?,
        })
    }

    /// Everyone of this instance who shares their numbers.
    pub async fn online_sharing_people(&self) -> Result<Vec<OnlinePerson>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(
                "SELECT user_id, public_name, share_stats, hub_player, friend_code
                 FROM online_people WHERE share_stats ORDER BY user_id",
            )
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(person)
            .collect::<core::result::Result<_, _>>()?)
    }

    /// Gives `user` a chest of `key`, to open like any other.
    pub async fn give_chest(&self, user: UserId, key: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("INSERT INTO chests (user_id, key) VALUES ($1, $2)")
            .bind(to_db(user.0))
            .bind(key)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Gives `user` one more of a furniture piece. Their house must exist.
    pub async fn give_piece(&self, user: UserId, piece: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO house_furniture (user_id, piece, count) VALUES ($1, $2, 1)
             ON CONFLICT (user_id, piece) DO UPDATE SET count = house_furniture.count + 1",
        )
        .bind(to_db(user.0))
        .bind(piece)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

impl Repository {
    /// Takes `count` of a pocket item. `false`, taking nothing, when short.
    pub async fn take_pocket(&self, user: UserId, item: &str, count: u32) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "UPDATE world_pocket SET count = count - $3
                 WHERE user_id = $1 AND item = $2 AND count >= $3",
            )
            .bind(to_db(user.0))
            .bind(item)
            .bind(i32::try_from(count).unwrap_or(i32::MAX))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    pub async fn give_pocket(&self, user: UserId, item: &str, count: u32) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO world_pocket (user_id, item, count) VALUES ($1, $2, $3)
             ON CONFLICT (user_id, item) DO UPDATE SET count = world_pocket.count + $3",
        )
        .bind(to_db(user.0))
        .bind(item)
        .bind(i32::try_from(count).unwrap_or(i32::MAX))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Takes `count` of a furniture piece, leaving at least `keep` (the ones
    /// placed in the house). `false`, taking nothing, when short.
    pub async fn take_piece(
        &self,
        user: UserId,
        piece: &str,
        count: u32,
        keep: u32,
    ) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "UPDATE house_furniture SET count = count - $3
                 WHERE user_id = $1 AND piece = $2 AND count >= $3 + $4",
            )
            .bind(to_db(user.0))
            .bind(piece)
            .bind(i32::try_from(count).unwrap_or(i32::MAX))
            .bind(i32::try_from(keep).unwrap_or(i32::MAX))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// Takes one creature of a species the person has more than one of.
    pub async fn take_creature(&self, user: UserId, species: &str) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "UPDATE creatures SET count = count - 1
                 WHERE user_id = $1 AND species = $2 AND count >= 2",
            )
            .bind(to_db(user.0))
            .bind(species)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// Gives one creature of `species`: a new one at level 1, or one more of
    /// a species the person has.
    pub async fn give_creature(&self, user: UserId, species: &str, rarity: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO creatures (user_id, species, rarity, count) VALUES ($1, $2, $3, 1)
             ON CONFLICT (user_id, species) DO UPDATE SET count = creatures.count + 1",
        )
        .bind(to_db(user.0))
        .bind(species)
        .bind(rarity)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
