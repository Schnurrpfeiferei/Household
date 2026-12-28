//! Storage of who did what: one row per ticked household chore.

use super::*;
use crate::protocol::activity::{
    ActivityCount, ActivityEntry, ActivityResponse, MAX_ACTIVITY_ENTRIES,
};

impl Repository {
    /// Notes that `user` did a household task. A personal task is not logged.
    pub async fn log_chore(&self, user: UserId, task_id: u64, title: &str) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO chore_log (household_id, user_id, task_id, title)
             SELECT t.household_id, $1, t.id, $3 FROM tasks t
             WHERE t.id = $2 AND t.household_id IS NOT NULL
               AND t.household_id IN (SELECT household_id FROM household_members WHERE user_id = $1)",
        )
        .bind(to_db(user.0))
        .bind(to_db(task_id))
        .bind(title.to_owned())
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Takes the latest log row of `user` for a task back.
    pub async fn unlog_chore(&self, user: UserId, task_id: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "DELETE FROM chore_log WHERE id = (
                 SELECT id FROM chore_log WHERE user_id = $1 AND task_id = $2
                 ORDER BY done_at DESC, id DESC LIMIT 1)",
        )
        .bind(to_db(user.0))
        .bind(to_db(task_id))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The chores of the households `user` belongs to over the last `days` days.
    pub async fn activity(&self, user: UserId, days: u32) -> Result<ActivityResponse> {
        let mut tx = conn()?.begin().await?;
        let visible =
            "household_id IN (SELECT household_id FROM household_members WHERE user_id = $1)
                       AND done_at > now() - make_interval(days => $2)";
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT household_id, user_id, task_id, title, EXTRACT(EPOCH FROM done_at)::BIGINT AS at
                 FROM chore_log WHERE {visible} ORDER BY done_at DESC, id DESC LIMIT {MAX_ACTIVITY_ENTRIES}"
            )))
            .bind(to_db(user.0))
            .bind(i32::try_from(days).unwrap_or(7))
            .fetch_all()
            .await?;
        let entries = rows
            .iter()
            .map(|row| {
                Ok(ActivityEntry {
                    household: from_db(row.try_get("household_id")?),
                    user: UserId(from_db(row.try_get("user_id")?)),
                    task: from_db(row.try_get("task_id")?),
                    title: row.try_get("title")?,
                    at: row.try_get("at")?,
                })
            })
            .collect::<core::result::Result<Vec<_>, laravel::db::sqlx::Error>>()?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT household_id, user_id, COUNT(*) AS n FROM chore_log WHERE {visible}
                 GROUP BY household_id, user_id ORDER BY n DESC, user_id"
            )))
            .bind(to_db(user.0))
            .bind(i32::try_from(days).unwrap_or(7))
            .fetch_all()
            .await?;
        let counts = rows
            .iter()
            .map(|row| {
                let n: i64 = row.try_get("n")?;
                Ok(ActivityCount {
                    household: from_db(row.try_get("household_id")?),
                    user: UserId(from_db(row.try_get("user_id")?)),
                    count: u32::try_from(n).unwrap_or(u32::MAX),
                })
            })
            .collect::<core::result::Result<Vec<_>, laravel::db::sqlx::Error>>()?;
        let now: i64 = tx
            .query("SELECT EXTRACT(EPOCH FROM now())::BIGINT AS now")
            .fetch_one()
            .await?
            .try_get("now")?;
        tx.commit().await?;
        Ok(ActivityResponse {
            entries,
            counts,
            now,
        })
    }
}
