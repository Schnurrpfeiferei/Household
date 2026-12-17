//! Storage of the Hub (#281): registered instances, the nonces of their
//! signed calls and the flags of failed plausibility checks.

use super::*;
use crate::protocol::hub::{HubInstance, PROBATION_DAYS};

const DAY_MS: u64 = 24 * 3600 * 1000;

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
    pub local: bool,
}

impl StoredInstance {
    /// Until when it has no ranked access. The Hub itself has no probation.
    pub fn probation_until_ms(&self) -> Option<u64> {
        let verified = self.verified_at_ms?;
        Some(if self.local {
            verified
        } else {
            verified + PROBATION_DAYS * DAY_MS
        })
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
    banned_at IS NOT NULL AS banned, ban_reason, flags, local";

fn instance(row: &PgRow) -> core::result::Result<StoredInstance, laravel::db::sqlx::Error> {
    let verified: Option<i64> = row.try_get("verified_ms")?;
    let flags: i32 = row.try_get("flags")?;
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
        local: row.try_get("local")?,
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

    /// Registers the Hub as an instance of its own, verified at once, or gives
    /// it a new key. Returns its id.
    pub async fn hub_register_local(
        &self,
        domain: &str,
        name: &str,
        public_key: &str,
    ) -> Result<u64> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(
                "INSERT INTO hub_instances
                   (domain, email, name, public_key, challenge, verified_at, local)
                 VALUES ($1, '', $2, $3, '', now(), true)
                 ON CONFLICT (domain) DO UPDATE SET public_key = EXCLUDED.public_key,
                   pending_key = NULL, local = true,
                   verified_at = coalesce(hub_instances.verified_at, now())
                 RETURNING id",
            )
            .bind(domain)
            .bind(name)
            .bind(public_key)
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
    pub async fn hub_mark_verified(&self, instance: u64, key: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "UPDATE hub_instances SET public_key = $2, pending_key = NULL,
               verified_at = coalesce(verified_at, now())
             WHERE id = $1",
        )
        .bind(to_db(instance))
        .bind(key)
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
                local: i.local,
            });
        }
        Ok(out)
    }

    /// Bans or unbans an instance. `false` when there is no such instance.
    /// The Hub itself cannot be banned.
    pub async fn hub_set_ban(&self, instance: u64, reason: Option<&str>) -> Result<bool> {
        let mut tx = conn()?.begin().await?;
        let done = tx
            .query(
                "UPDATE hub_instances SET
                   banned_at = CASE WHEN $2::text IS NULL THEN NULL ELSE now() END,
                   ban_reason = $2
                 WHERE id = $1 AND NOT local",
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
