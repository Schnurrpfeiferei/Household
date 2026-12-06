//! Storage of the pantry: the staples a space leaves off shopping lists.

use std::collections::HashSet;

use super::wishlist::household_of;
use super::*;
use crate::protocol::pantry::{PantryResponse, Staple, default_staples, staple_key};

fn staple(row: &PgRow) -> core::result::Result<Staple, laravel::db::sqlx::Error> {
    Ok(Staple {
        id: from_db(row.try_get("id")?),
        name: row.try_get("name")?,
    })
}

async fn put_defaults(connection: &mut Tx<'_>, pantry: i64, language: Option<&str>) -> Result<()> {
    for name in default_staples(language) {
        connection
            .query(
                "INSERT INTO pantry_staples (pantry_id, name, name_key) VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING",
            )
            .bind(pantry)
            .bind(*name)
            .bind(staple_key(name))
            .execute()
            .await?;
    }
    Ok(())
}

/// The pantry of `space`, made with the default staples in `language` when
/// there is none yet. `user` must be allowed in the space.
pub(super) async fn ensure_pantry(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    language: Option<&str>,
) -> Result<i64> {
    let me = to_db(user.0);
    let household = household_of(connection, user, space).await?;
    let find = match household {
        Some(_) => "SELECT id FROM pantries WHERE household_id = $1",
        None => "SELECT id FROM pantries WHERE household_id IS NULL AND owner_id = $1",
    };
    let key = household.unwrap_or(me);
    if let Some(row) = connection.query(find).bind(key).fetch_optional().await? {
        return Ok(row.try_get("id")?);
    }
    let made = connection
        .query(
            "INSERT INTO pantries (owner_id, household_id) VALUES ($1, $2)
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(me)
        .bind(household)
        .fetch_optional()
        .await?;
    match made {
        Some(row) => {
            let id: i64 = row.try_get("id")?;
            put_defaults(connection, id, language).await?;
            Ok(id)
        }
        None => Ok(connection
            .query(find)
            .bind(key)
            .fetch_one()
            .await?
            .try_get("id")?),
    }
}

/// The keys of the staples of a pantry, for leaving ingredients out.
pub(super) async fn staple_keys(connection: &mut Tx<'_>, pantry: i64) -> Result<HashSet<String>> {
    let rows = connection
        .query("SELECT name_key FROM pantry_staples WHERE pantry_id = $1")
        .bind(pantry)
        .fetch_all()
        .await?;
    rows.iter()
        .map(|row| row.try_get("name_key").map_err(StoreError::from))
        .collect()
}

async fn staples(connection: &mut Tx<'_>, pantry: i64) -> Result<Vec<Staple>> {
    let rows = connection
        .query("SELECT id, name FROM pantry_staples WHERE pantry_id = $1 ORDER BY name_key")
        .bind(pantry)
        .fetch_all()
        .await?;
    Ok(rows
        .iter()
        .map(staple)
        .collect::<core::result::Result<_, _>>()?)
}

impl Repository {
    /// The staples of a space; the first call makes the pantry.
    pub async fn pantry(
        &self,
        user: UserId,
        space: TaskSpace,
        language: Option<&str>,
    ) -> Result<PantryResponse> {
        let mut tx = conn()?.begin().await?;
        let pantry = ensure_pantry(&mut tx, user, space, language).await?;
        let found = staples(&mut tx, pantry).await?;
        tx.commit().await?;
        Ok(PantryResponse { staples: found })
    }

    /// Adds a staple; one that is there already (ignoring case and extra
    /// white space) is returned as it is.
    pub async fn add_staple(
        &self,
        user: UserId,
        space: TaskSpace,
        name: &str,
        language: Option<&str>,
    ) -> Result<Staple> {
        let mut tx = conn()?.begin().await?;
        let pantry = ensure_pantry(&mut tx, user, space, language).await?;
        tx.query(
            "INSERT INTO pantry_staples (pantry_id, name, name_key) VALUES ($1, $2, $3)
             ON CONFLICT DO NOTHING",
        )
        .bind(pantry)
        .bind(name)
        .bind(staple_key(name))
        .execute()
        .await?;
        let row = tx
            .query("SELECT id, name FROM pantry_staples WHERE pantry_id = $1 AND name_key = $2")
            .bind(pantry)
            .bind(staple_key(name))
            .fetch_one()
            .await?;
        let found = staple(&row)?;
        tx.commit().await?;
        Ok(found)
    }

    /// Removes a staple of a pantry the caller may use.
    pub async fn remove_staple(&self, user: UserId, id: u64) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT s.id FROM pantry_staples s JOIN pantries t ON t.id = s.pantry_id
                 WHERE s.id = $2 AND {VISIBLE_TO}"
            )))
            .bind(to_db(user.0))
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        if row.is_none() {
            return Err(StoreError::NoSuchPantry);
        }
        tx.query("DELETE FROM pantry_staples WHERE id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Replaces the staples of a space with the defaults in `language`.
    pub async fn reset_pantry(
        &self,
        user: UserId,
        space: TaskSpace,
        language: Option<&str>,
    ) -> Result<PantryResponse> {
        let mut tx = conn()?.begin().await?;
        let pantry = ensure_pantry(&mut tx, user, space, language).await?;
        tx.query("DELETE FROM pantry_staples WHERE pantry_id = $1")
            .bind(pantry)
            .execute()
            .await?;
        put_defaults(&mut tx, pantry, language).await?;
        let found = staples(&mut tx, pantry).await?;
        tx.commit().await?;
        Ok(PantryResponse { staples: found })
    }
}
