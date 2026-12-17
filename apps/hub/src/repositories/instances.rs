//! Storage of the Hub (#281): registered instances, the nonces of their
//! signed calls and the flags of failed plausibility checks.

use super::*;
use crate::protocol::hub::HubInstance;

/// An instance as the Hub keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredInstance {
    pub id: u64,
    pub domain: String,
    pub name: String,
    pub email: String,
    /// The key that signs its calls; none before the first domain check.
    pub public_key: Option<String>,
    /// A new key that waits for a domain check.
    pub pending_key: Option<String>,
    pub challenge: String,
    pub created_at_ms: u64,
    pub verified_at_ms: Option<u64>,
    pub banned: bool,
    pub ban_reason: Option<String>,
    pub flags: u32,
    /// When ranked play opens: the domain check plus the probation, or
    /// earlier if the admin ended the probation. None before the check.
    pub ranked_from_ms: Option<u64>,
}

impl StoredInstance {
    /// Until when it has no ranked access.
    pub fn probation_until_ms(&self) -> Option<u64> {
        self.ranked_from_ms
    }

    /// Verified, out of probation and not banned.
    pub fn ranked(&self, now_ms: u64) -> bool {
        !self.banned
            && self
                .probation_until_ms()
                .is_some_and(|until| until <= now_ms)
    }
}

const INSTANCE_COLUMNS: &str = "id, domain, name, email, public_key, pending_key, challenge,
    (extract(epoch FROM created_at) * 1000)::bigint AS created_ms,
    (extract(epoch FROM verified_at) * 1000)::bigint AS verified_ms,
    banned_at IS NOT NULL AS banned, ban_reason, flags,
    (extract(epoch FROM ranked_from) * 1000)::bigint AS ranked_from_ms";

fn instance(row: &PgRow) -> core::result::Result<StoredInstance, laravel::db::sqlx::Error> {
    let verified: Option<i64> = row.try_get("verified_ms")?;
    let flags: i32 = row.try_get("flags")?;
    let ranked_from: Option<i64> = row.try_get("ranked_from_ms")?;
    Ok(StoredInstance {
        id: from_db(row.try_get("id")?),
        domain: row.try_get("domain")?,
        name: row.try_get("name")?,
        email: row.try_get("email")?,
        public_key: row.try_get("public_key")?,
        pending_key: row.try_get("pending_key")?,
        challenge: row.try_get("challenge")?,
        created_at_ms: from_db(row.try_get("created_ms")?),
        verified_at_ms: verified.map(from_db),
        banned: row.try_get("banned")?,
        ban_reason: row.try_get("ban_reason")?,
        flags: u32::try_from(flags).unwrap_or_default(),
        ranked_from_ms: ranked_from.map(from_db),
    })
}

impl Repository {
    /// Whether a banned instance used this domain or this email.
    pub async fn hub_banned(&self, domain: &str, email: &str) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "SELECT 1 AS one FROM hub_instances
                 WHERE (domain = $1 OR email = $2) AND banned_at IS NOT NULL LIMIT 1",
            )
            .bind(domain)
            .bind(email)
            .fetch_optional()
            .await?;
        Ok(row.is_some())
    }

    /// Registers `domain`, or registers it again. Until the domain check has
    /// passed once anything may change; after that the new key only waits in
    /// `pending_key`, and the name and email stay. Returns the instance's id.
    pub async fn hub_register(
        &self,
        domain: &str,
        email: &str,
        name: &str,
        public_key: &str,
        challenge: &str,
    ) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_instances (domain, email, name, public_key, challenge)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (domain) DO UPDATE SET
                   email = CASE WHEN hub_instances.verified_at IS NULL THEN EXCLUDED.email
                                ELSE hub_instances.email END,
                   name = CASE WHEN hub_instances.verified_at IS NULL THEN EXCLUDED.name
                               ELSE hub_instances.name END,
                   public_key = CASE WHEN hub_instances.verified_at IS NULL
                                     THEN EXCLUDED.public_key ELSE hub_instances.public_key END,
                   pending_key = CASE WHEN hub_instances.verified_at IS NULL THEN NULL
                                      ELSE EXCLUDED.public_key END,
                   challenge = EXCLUDED.challenge
                 RETURNING id",
            )
            .bind(domain)
            .bind(email)
            .bind(name)
            .bind(public_key)
            .bind(challenge)
            .fetch_one()
            .await?;
        tx.commit().await?;
        Ok(from_db(row.try_get("id")?))
    }

    pub async fn hub_instance(&self, id: u64) -> Result<Option<StoredInstance>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {INSTANCE_COLUMNS} FROM hub_instances WHERE id = $1"
            )))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(instance).transpose()?)
    }

    /// Notes a nonce of `instance`. `false` when it was used before. Nonces
    /// older than twice the allowed clock skew are dropped on the way.
    pub async fn hub_use_nonce(&self, instance: u64, nonce: &str) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "DELETE FROM hub_nonces
             WHERE instance_id = $1 AND seen_at < now() - interval '10 minutes'",
        )
        .bind(to_db(instance))
        .execute()
        .await?;
        let fresh = tx
            .query(
                "INSERT INTO hub_nonces (instance_id, nonce) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
            )
            .bind(to_db(instance))
            .bind(nonce)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(fresh.rows_affected() == 1)
    }

    /// The domain check passed for `key`: it becomes the instance's key, and
    /// the first pass starts probation.
    pub async fn hub_mark_verified(
        &self,
        instance: u64,
        key: &str,
        probation_days: u64,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "UPDATE hub_instances SET public_key = $2, pending_key = NULL,
               verified_at = coalesce(verified_at, now()),
               ranked_from = coalesce(ranked_from, now() + make_interval(days => $3::int))
             WHERE id = $1",
        )
        .bind(to_db(instance))
        .bind(key)
        .bind(i32::try_from(probation_days).unwrap_or(i32::MAX))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Every instance, newest first.
    pub async fn hub_instances(&self) -> Result<Vec<HubInstance>> {
        let mut tx = conn()?.begin().await?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {INSTANCE_COLUMNS} FROM hub_instances ORDER BY id DESC"
            )))
            .fetch_all()
            .await?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            let i = instance(row)?;
            out.push(HubInstance {
                probation_until_ms: i.probation_until_ms(),
                id: i.id,
                domain: i.domain,
                name: i.name,
                email: i.email,
                created_at_ms: i.created_at_ms,
                verified_at_ms: i.verified_at_ms,
                banned: i.banned,
                ban_reason: i.ban_reason,
                flags: i.flags,
            });
        }
        Ok(out)
    }

    /// Bans or unbans an instance. `false` when there is no such instance.
    pub async fn hub_set_ban(&self, instance: u64, reason: Option<&str>) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "UPDATE hub_instances SET
                   banned_at = CASE WHEN $2::text IS NULL THEN NULL ELSE now() END,
                   ban_reason = $2
                 WHERE id = $1",
            )
            .bind(to_db(instance))
            .bind(reason)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(done.rows_affected() == 1)
    }

    /// Notes data of `instance` that failed a plausibility check.
    pub async fn hub_flag(&self, instance: u64, reason: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("INSERT INTO hub_flags (instance_id, reason) VALUES ($1, $2)")
            .bind(to_db(instance))
            .bind(reason)
            .execute()
            .await?;
        tx.query("UPDATE hub_instances SET flags = flags + 1 WHERE id = $1")
            .bind(to_db(instance))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }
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

pub fn hub_player(row: &PgRow) -> core::result::Result<HubPlayer, laravel::db::sqlx::Error> {
    Ok(HubPlayer {
        id: from_db(row.try_get("id")?),
        instance_id: from_db(row.try_get("instance_id")?),
        local_user: from_db(row.try_get("local_user")?),
        name: row.try_get("name")?,
        friend_code: row.try_get("friend_code")?,
    })
}

/// People of instances who opted in.
impl Repository {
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
