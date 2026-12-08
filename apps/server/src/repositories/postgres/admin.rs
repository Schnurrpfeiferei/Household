//! Storage for the admin dashboard (#134): lists and counts of accounts and
//! households, banning and deleting. Nothing here reads what a household
//! wrote; items are only counted.

use super::*;
use crate::repositories::admin::{
    AdminHousehold, AdminHouseholdDetail, AdminHouseholds, AdminMember, AdminUser, AdminUsers,
    ListQuery, Overview, PER_PAGE, Point,
};

const HOUSEHOLD_ITEMS: &str =
    "(SELECT count(*) FROM recipes WHERE household_id = h.id AND NOT deleted)
     + (SELECT count(*) FROM tasks WHERE household_id = h.id AND NOT deleted)
     + (SELECT count(*) FROM notes WHERE household_id = h.id AND NOT deleted)
     + (SELECT count(*) FROM expenses WHERE household_id = h.id AND NOT deleted)";

fn offset(page: u32) -> i64 {
    i64::from(page.max(1) - 1) * i64::from(PER_PAGE)
}

fn household_row(row: &PgRow) -> core::result::Result<AdminHousehold, laravel::db::sqlx::Error> {
    Ok(AdminHousehold {
        id: from_db(row.try_get("id")?),
        name: row.try_get("name")?,
        created_ms: from_db(row.try_get("created_ms")?),
        members: u32::try_from(row.try_get::<i64, _>("members")?).unwrap_or(u32::MAX),
        owners: row.try_get("owners")?,
        items: from_db(row.try_get("items")?),
    })
}

fn points(rows: &[PgRow]) -> Result<Vec<Point>> {
    rows.iter()
        .map(|row| {
            Ok(Point {
                label: row.try_get("label")?,
                value: from_db(row.try_get("value")?),
            })
        })
        .collect::<core::result::Result<_, laravel::db::sqlx::Error>>()
        .map_err(Into::into)
}

impl Repository {
    /// Notes that an account was seen now. The row for the day is written at
    /// most once, and `last_seen_at` at most every ten minutes, so that a busy
    /// account does not make a write of every request.
    pub async fn touch_activity(&self, user: UserId) -> Result<()> {
        let touched = conn()?
            .query(
                "UPDATE users SET last_seen_at = now()
                 WHERE id = $1 AND (last_seen_at IS NULL OR last_seen_at < now() - interval '10 minutes')",
            )
            .bind(to_db(user.0))
            .execute()
            .await?;
        if touched.rows_affected() > 0 {
            conn()?
                .query(
                    "INSERT INTO user_activity (day, user_id) VALUES (current_date, $1)
                     ON CONFLICT DO NOTHING",
                )
                .bind(to_db(user.0))
                .execute()
                .await?;
        }
        Ok(())
    }

    /// The figures and the charts for the last `days` days.
    pub async fn admin_overview(&self, days: u32, now_ms: u64) -> Result<Overview> {
        let days = i32::try_from(days).unwrap_or(30);
        let totals = conn()?
            .query(
                "SELECT
                   (SELECT count(*) FROM users WHERE email IS NOT NULL) AS accounts,
                   (SELECT count(*) FROM households) AS households,
                   (SELECT count(*) FROM users WHERE banned_at IS NOT NULL) AS banned,
                   (SELECT count(*) FROM invites
                     WHERE used_at IS NULL AND cancelled_at IS NULL
                       AND expires_at > to_timestamp($1::double precision / 1000)) AS open_invites,
                   (SELECT count(*) FROM user_activity WHERE day = current_date) AS active_today",
            )
            .bind(now_ms as f64)
            .fetch_one()
            .await?;
        let new_accounts = conn()?
            .query(
                "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(u.id) AS value
                 FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
                 LEFT JOIN users u ON u.email IS NOT NULL AND u.created_at::date = d::date
                 GROUP BY d ORDER BY d",
            )
            .bind(days)
            .fetch_all()
            .await?;
        let new_households = conn()?
            .query(
                "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(h.id) AS value
                 FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
                 LEFT JOIN households h ON h.created_at::date = d::date
                 GROUP BY d ORDER BY d",
            )
            .bind(days)
            .fetch_all()
            .await?;
        let active_accounts = conn()?
            .query(
                "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(a.user_id) AS value
                 FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
                 LEFT JOIN user_activity a ON a.day = d::date
                 GROUP BY d ORDER BY d",
            )
            .bind(days)
            .fetch_all()
            .await?;
        let content = conn()?
            .query(
                "SELECT label, value FROM (
                   SELECT 'recipes' AS label, count(*) AS value FROM recipes WHERE NOT deleted
                   UNION ALL SELECT 'tasks', count(*) FROM tasks WHERE NOT deleted
                   UNION ALL SELECT 'notes', count(*) FROM notes WHERE NOT deleted
                   UNION ALL SELECT 'contacts', count(*) FROM contacts WHERE NOT deleted
                   UNION ALL SELECT 'expenses', count(*) FROM expenses WHERE NOT deleted
                   UNION ALL SELECT 'inventory', count(*) FROM items WHERE NOT deleted
                   UNION ALL SELECT 'documents', count(*) FROM documents
                 ) kinds ORDER BY value DESC, label",
            )
            .fetch_all()
            .await?;
        let household_sizes = conn()?
            .query(
                "SELECT CASE WHEN n >= 5 THEN '5+' ELSE n::text END AS label, count(*) AS value
                 FROM (SELECT count(*) AS n FROM household_members GROUP BY household_id) sizes
                 GROUP BY 1 ORDER BY 1",
            )
            .fetch_all()
            .await?;
        let imports_done = import_series("done", days).await?;
        let imports_failed = import_series("failed", days).await?;
        Ok(Overview {
            days: u32::try_from(days).unwrap_or(30),
            accounts: from_db(totals.try_get("accounts")?),
            households: from_db(totals.try_get("households")?),
            banned: from_db(totals.try_get("banned")?),
            open_invites: from_db(totals.try_get("open_invites")?),
            active_today: from_db(totals.try_get("active_today")?),
            new_accounts: points(&new_accounts)?,
            new_households: points(&new_households)?,
            active_accounts: points(&active_accounts)?,
            content: points(&content)?,
            household_sizes: points(&household_sizes)?,
            imports_done: points(&imports_done)?,
            imports_failed: points(&imports_failed)?,
        })
    }

    /// One page of accounts, newest first, matching the search text in the
    /// public name.
    pub async fn admin_users(&self, query: &ListQuery) -> Result<AdminUsers> {
        let page = query.page.max(1);
        let total: i64 = conn()?
            .query(
                "SELECT count(*) AS n FROM users
                 WHERE email IS NOT NULL AND coalesce(nullif(public_name, ''), split_part(email, '@', 1)) ILIKE '%' || $1 || '%'",
            )
            .bind(query.search.as_str())
            .fetch_one()
            .await?
            .try_get("n")?;
        let rows = conn()?
            .query(
                "SELECT u.id, coalesce(nullif(u.public_name, ''), split_part(u.email, '@', 1)) AS name, u.is_admin, u.banned_at IS NOT NULL AS banned,
                   (extract(epoch FROM u.created_at) * 1000)::bigint AS created_ms,
                   (extract(epoch FROM u.last_seen_at) * 1000)::bigint AS last_seen_ms,
                   (SELECT count(*) FROM sessions s
                     WHERE s.user_id = u.id AND s.expires_at > now()) AS sessions,
                   coalesce(
                     (SELECT array_agg(h.name ORDER BY h.name) FROM household_members m
                       JOIN households h ON h.id = m.household_id WHERE m.user_id = u.id),
                     '{}') AS households
                 FROM users u
                 WHERE u.email IS NOT NULL AND coalesce(nullif(u.public_name, ''), split_part(u.email, '@', 1)) ILIKE '%' || $1 || '%'
                 ORDER BY u.created_at DESC, u.id DESC LIMIT $2 OFFSET $3",
            )
            .bind(query.search.as_str())
            .bind(i64::from(PER_PAGE))
            .bind(offset(page))
            .fetch_all()
            .await?;
        let users = rows
            .iter()
            .map(|row| {
                Ok(AdminUser {
                    id: from_db(row.try_get("id")?),
                    name: row.try_get("name")?,
                    is_admin: row.try_get("is_admin")?,
                    banned: row.try_get("banned")?,
                    created_ms: from_db(row.try_get("created_ms")?),
                    last_seen_ms: row.try_get::<Option<i64>, _>("last_seen_ms")?.map(from_db),
                    sessions: u32::try_from(row.try_get::<i64, _>("sessions")?).unwrap_or(0),
                    households: row.try_get("households")?,
                })
            })
            .collect::<core::result::Result<Vec<_>, laravel::db::sqlx::Error>>()?;
        Ok(AdminUsers {
            users,
            total: from_db(total),
            page,
            per_page: PER_PAGE,
        })
    }

    /// One page of households, newest first, matching the search text in the
    /// name.
    pub async fn admin_households(&self, query: &ListQuery) -> Result<AdminHouseholds> {
        let page = query.page.max(1);
        let total: i64 = conn()?
            .query("SELECT count(*) AS n FROM households WHERE name ILIKE '%' || $1 || '%'")
            .bind(query.search.as_str())
            .fetch_one()
            .await?
            .try_get("n")?;
        let sql = format!(
            "SELECT h.id, h.name,
               (extract(epoch FROM h.created_at) * 1000)::bigint AS created_ms,
               (SELECT count(*) FROM household_members m WHERE m.household_id = h.id) AS members,
               coalesce((SELECT array_agg(coalesce(nullif(u.public_name, ''), split_part(u.email, '@', 1)) ORDER BY m.joined)
                 FROM household_members m JOIN users u ON u.id = m.user_id
                 WHERE m.household_id = h.id AND m.is_owner), '{{}}') AS owners,
               ({HOUSEHOLD_ITEMS}) AS items
             FROM households h WHERE h.name ILIKE '%' || $1 || '%'
             ORDER BY h.created_at DESC, h.id DESC LIMIT $2 OFFSET $3"
        );
        let rows = conn()?
            .query(AssertSqlSafe(sql))
            .bind(query.search.as_str())
            .bind(i64::from(PER_PAGE))
            .bind(offset(page))
            .fetch_all()
            .await?;
        let households = rows
            .iter()
            .map(household_row)
            .collect::<core::result::Result<Vec<_>, _>>()?;
        Ok(AdminHouseholds {
            households,
            total: from_db(total),
            page,
            per_page: PER_PAGE,
        })
    }

    /// A household with its members.
    pub async fn admin_household(&self, id: u64) -> Result<AdminHouseholdDetail> {
        let sql = format!(
            "SELECT h.id, h.name,
               (extract(epoch FROM h.created_at) * 1000)::bigint AS created_ms,
               (SELECT count(*) FROM household_members m WHERE m.household_id = h.id) AS members,
               coalesce((SELECT array_agg(coalesce(nullif(u.public_name, ''), split_part(u.email, '@', 1)) ORDER BY m.joined)
                 FROM household_members m JOIN users u ON u.id = m.user_id
                 WHERE m.household_id = h.id AND m.is_owner), '{{}}') AS owners,
               ({HOUSEHOLD_ITEMS}) AS items
             FROM households h WHERE h.id = $1"
        );
        let row = conn()?
            .query(AssertSqlSafe(sql))
            .bind(to_db(id))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchHousehold)?;
        let members = conn()?
            .query(
                "SELECT u.id, coalesce(nullif(u.public_name, ''), split_part(u.email, '@', 1)) AS name, m.is_owner
                 FROM household_members m JOIN users u ON u.id = m.user_id
                 WHERE m.household_id = $1 ORDER BY m.joined",
            )
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| {
                Ok(AdminMember {
                    id: from_db(row.try_get("id")?),
                    name: row.try_get("name")?,
                    is_owner: row.try_get("is_owner")?,
                })
            })
            .collect::<core::result::Result<Vec<_>, laravel::db::sqlx::Error>>()?;
        Ok(AdminHouseholdDetail {
            household: household_row(&row)?,
            members,
        })
    }

    /// Bans or unbans an account. A ban ends its sessions at once. The admin
    /// cannot be banned.
    pub async fn set_banned(&self, id: u64, banned: bool) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT is_admin FROM users WHERE id = $1 AND email IS NOT NULL FOR UPDATE")
            .bind(to_db(id))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchMember)?;
        if banned && row.try_get::<bool, _>("is_admin")? {
            return Err(StoreError::AdminProtected);
        }
        tx.query(
            "UPDATE users SET banned_at = CASE WHEN $2 THEN coalesce(banned_at, now()) END
             WHERE id = $1",
        )
        .bind(to_db(id))
        .bind(banned)
        .execute()
        .await?;
        if banned {
            tx.query("DELETE FROM sessions WHERE user_id = $1")
                .bind(to_db(id))
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Deletes an account with what it owns. In each household it leaves, the
    /// longest member becomes owner if no owner is left, and a household with
    /// no member is deleted. The admin cannot be deleted.
    pub async fn delete_user(&self, id: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT is_admin FROM users WHERE id = $1 AND email IS NOT NULL FOR UPDATE")
            .bind(to_db(id))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchMember)?;
        if row.try_get::<bool, _>("is_admin")? {
            return Err(StoreError::AdminProtected);
        }
        let households = tx
            .query("SELECT household_id FROM household_members WHERE user_id = $1")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        // Messages have no cascade: the author's go with the account.
        tx.query("DELETE FROM messages WHERE author_id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        tx.query("DELETE FROM users WHERE id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        for row in &households {
            let household: i64 = row.try_get("household_id")?;
            tx.query(
                "UPDATE household_members SET is_owner = true
                 WHERE household_id = $1
                   AND user_id = (SELECT user_id FROM household_members
                                  WHERE household_id = $1 ORDER BY joined LIMIT 1)
                   AND NOT EXISTS (SELECT 1 FROM household_members
                                   WHERE household_id = $1 AND is_owner)",
            )
            .bind(household)
            .execute()
            .await?;
            tx.query(
                "DELETE FROM households h WHERE h.id = $1
                 AND NOT EXISTS (SELECT 1 FROM household_members WHERE household_id = h.id)",
            )
            .bind(household)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Deletes a household with everything in it.
    pub async fn delete_household(&self, id: u64) -> Result<()> {
        let removed = conn()?
            .query("DELETE FROM households WHERE id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        if removed.rows_affected() == 0 {
            return Err(StoreError::NoSuchHousehold);
        }
        Ok(())
    }
}

async fn import_series(status: &str, days: i32) -> Result<Vec<PgRow>> {
    Ok(conn()?
        .query(
            "SELECT to_char(d::date, 'YYYY-MM-DD') AS label, count(j.id) AS value
             FROM generate_series(current_date - ($1::int - 1), current_date, interval '1 day') d
             LEFT JOIN import_jobs j ON j.created_at::date = d::date AND j.status = $2
             GROUP BY d ORDER BY d",
        )
        .bind(days)
        .bind(status)
        .fetch_all()
        .await?)
}
