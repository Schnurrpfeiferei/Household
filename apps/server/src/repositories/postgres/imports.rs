//! Storage of import jobs.

use super::*;
use crate::protocol::import::{
    ImportDraft, ImportFailure, ImportJob, ImportKind, ImportStatus, ImportStep,
};

const COLUMNS: &str = "id, kind, status, step, failure, draft::text AS draft";

/// A job a worker has taken.
#[derive(Debug, Clone)]
pub struct ClaimedImport {
    pub id: u64,
    pub owner: UserId,
    pub kind: ImportKind,
    pub input: String,
    /// The photo of a photo import.
    pub payload: Option<Vec<u8>>,
}

/// Seconds without a sign of life after which a running job counts as dropped.
const STALE_SECONDS: i64 = 120;
/// Times a job may be started before it is given up.
const MAX_ATTEMPTS: i32 = 3;
/// Days a finished job is kept.
const KEEP_DAYS: i32 = 7;

fn text<T: serde::de::DeserializeOwned>(
    value: &str,
) -> core::result::Result<T, laravel::db::sqlx::Error> {
    serde_json::from_str(&format!("\"{value}\""))
        .map_err(|error| laravel::db::sqlx::Error::Decode(Box::new(error)))
}

fn word<T: serde::Serialize>(value: T) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .trim_matches('"')
        .to_owned()
}

fn job(row: &PgRow) -> core::result::Result<ImportJob, laravel::db::sqlx::Error> {
    let failure: Option<String> = row.try_get("failure")?;
    let draft: Option<String> = row.try_get("draft")?;
    let kind: String = row.try_get("kind")?;
    let status: String = row.try_get("status")?;
    let step: String = row.try_get("step")?;
    Ok(ImportJob {
        id: from_db(row.try_get("id")?),
        kind: text::<ImportKind>(&kind)?,
        status: text::<ImportStatus>(&status)?,
        step: text::<ImportStep>(&step)?,
        failure: failure.as_deref().map(text::<ImportFailure>).transpose()?,
        draft: draft
            .as_deref()
            .map(serde_json::from_str::<ImportDraft>)
            .transpose()
            .map_err(|error| laravel::db::sqlx::Error::Decode(Box::new(error)))?,
    })
}

impl Repository {
    /// How many of the person's jobs have not ended.
    pub async fn open_imports(&self, user: UserId) -> Result<u64> {
        let row = conn()?
            .query("SELECT COUNT(*) AS n FROM import_jobs WHERE owner_id = $1 AND status IN ('queued', 'running')")
            .bind(to_db(user.0))
            .fetch_one()
            .await?;
        Ok(from_db(row.try_get("n")?))
    }

    pub async fn create_import(
        &self,
        user: UserId,
        kind: ImportKind,
        input: &str,
        payload: Option<&[u8]>,
    ) -> Result<ImportJob> {
        let row = conn()?
            .query(AssertSqlSafe(format!(
                "INSERT INTO import_jobs (owner_id, kind, input, payload) VALUES ($1, $2, $3::jsonb, $4) RETURNING {COLUMNS}"
            )))
            .bind(to_db(user.0))
            .bind(word(kind))
            .bind(input)
            .bind(payload)
            .fetch_one()
            .await?;
        Ok(job(&row)?)
    }

    /// The job, if it is the person's own.
    pub async fn import_job(&self, user: UserId, id: u64) -> Result<ImportJob> {
        let row = conn()?
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM import_jobs WHERE id = $1 AND owner_id = $2"
            )))
            .bind(to_db(id))
            .bind(to_db(user.0))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchImport)?;
        Ok(job(&row)?)
    }

    /// Takes the oldest queued job and marks it running. A job that was running
    /// and has been quiet too long is taken again, or given up after
    /// `MAX_ATTEMPTS`. Several workers may call this at once.
    pub async fn claim_import(&self) -> Result<Option<ClaimedImport>> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "UPDATE import_jobs SET status = 'failed', step = 'queued', failure = 'interrupted', payload = NULL, updated_at = now()
             WHERE status = 'running' AND attempts >= $1
               AND updated_at < now() - make_interval(secs => $2)",
        )
        .bind(MAX_ATTEMPTS)
        .bind(STALE_SECONDS as f64)
        .execute()
        .await?;
        tx.query(
            "UPDATE import_jobs SET status = 'queued', step = 'queued', updated_at = now()
             WHERE status = 'running' AND updated_at < now() - make_interval(secs => $1)",
        )
        .bind(STALE_SECONDS as f64)
        .execute()
        .await?;
        let row = tx
            .query(
                "UPDATE import_jobs SET status = 'running', attempts = attempts + 1, updated_at = now()
                 WHERE id = (SELECT id FROM import_jobs WHERE status = 'queued'
                             ORDER BY id FOR UPDATE SKIP LOCKED LIMIT 1)
                 RETURNING id, owner_id, kind, input::text AS input, payload",
            )
            .fetch_optional()
            .await?;
        tx.commit().await?;
        Ok(match row {
            Some(row) => Some(ClaimedImport {
                id: from_db(row.try_get("id")?),
                owner: UserId(from_db(row.try_get("owner_id")?)),
                kind: text::<ImportKind>(&row.try_get::<String, _>("kind")?)?,
                input: row.try_get("input")?,
                payload: row.try_get("payload")?,
            }),
            None => None,
        })
    }

    pub async fn set_import_step(&self, id: u64, step: ImportStep) -> Result<()> {
        conn()?
            .query("UPDATE import_jobs SET step = $2, updated_at = now() WHERE id = $1 AND status = 'running'")
            .bind(to_db(id))
            .bind(word(step))
            .execute()
            .await?;
        Ok(())
    }

    pub async fn finish_import(
        &self,
        id: u64,
        outcome: &core::result::Result<ImportDraft, ImportFailure>,
    ) -> Result<()> {
        let (status, failure, draft) = match outcome {
            Ok(draft) => (
                "done",
                None,
                Some(
                    serde_json::to_string(draft)
                        .map_err(|error| StoreError::Backend(error.to_string()))?,
                ),
            ),
            Err(failure) => ("failed", Some(word(failure)), None),
        };
        let step = if outcome.is_ok() { "done" } else { "queued" };
        conn()?
            .query(
                "UPDATE import_jobs SET status = $2, step = $3, failure = $4, draft = $5::jsonb, payload = NULL, updated_at = now()
                 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(status)
            .bind(step)
            .bind(failure)
            .bind(draft)
            .execute()
            .await?;
        Ok(())
    }

    /// Ends a job whose result lives somewhere else, such as a receipt.
    pub async fn complete_import(&self, id: u64) -> Result<()> {
        conn()?
            .query(
                "UPDATE import_jobs SET status = 'done', step = 'done', payload = NULL, updated_at = now() WHERE id = $1",
            )
            .bind(to_db(id))
            .execute()
            .await?;
        Ok(())
    }

    /// Removes finished jobs that nobody needs any more.
    pub async fn purge_imports(&self) -> Result<()> {
        conn()?
            .query("DELETE FROM import_jobs WHERE status IN ('done', 'failed') AND updated_at < now() - make_interval(days => $1)")
            .bind(KEEP_DAYS)
            .execute()
            .await?;
        Ok(())
    }
}
