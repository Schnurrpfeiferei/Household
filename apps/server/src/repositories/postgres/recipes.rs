//! Storage of recipes: a row per recipe with its structured part as JSONB.

use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::recipe::{CreateRecipe, Recipe, RecipeFields, RecipesResponse};

const COLUMNS: &str =
    "t.id, t.household_id, t.data::text AS data, t.created_ms, t.deleted, t.version";

fn recipe(row: &PgRow) -> Result<Recipe> {
    let data: String = row.try_get("data")?;
    let deleted: bool = row.try_get("deleted")?;
    let fields = if deleted {
        RecipeFields::default()
    } else {
        serde_json::from_str(&data).map_err(|error| StoreError::Backend(error.to_string()))?
    };
    Ok(Recipe {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields,
        created: from_db(row.try_get("created_ms")?),
        deleted,
        version: from_db(row.try_get("version")?),
    })
}

fn json(fields: &RecipeFields) -> Result<String> {
    serde_json::to_string(fields).map_err(|error| StoreError::Backend(error.to_string()))
}

pub(super) async fn visible_recipe(
    connection: &mut Tx<'_>,
    user: UserId,
    id: u64,
) -> Result<Recipe> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM recipes t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchRecipe)?;
    recipe(&row)
}

impl Repository {
    /// Creates the recipe for `user`; the same key again returns the first.
    pub async fn create_recipe(
        &self,
        user: UserId,
        new: &CreateRecipe,
        now_ms: u64,
    ) -> Result<Recipe> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "recipe_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM recipe_keys k
                 JOIN recipes t ON t.id = k.recipe_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return recipe(&row);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO recipes AS t (owner_id, household_id, title, data, created_ms, version)
                 VALUES ($1, $2, $3, $4::jsonb, $5, $6) RETURNING {COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&new.fields.title)
            .bind(json(&new.fields)?)
            .bind(to_db(now_ms))
            .bind(version)
            .fetch_one()
            .await?;
        let created = recipe(&row)?;
        tx.query("INSERT INTO recipe_keys (user_id, key, recipe_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Replaces the fields of a recipe; the last change to arrive wins.
    pub async fn update_recipe(
        &self,
        user: UserId,
        id: u64,
        fields: &RecipeFields,
    ) -> Result<Recipe> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "recipe_head").await?;
        let mut found = visible_recipe(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchRecipe);
        }
        if found.fields != *fields {
            tx.query("UPDATE recipes SET title = $2, data = $3::jsonb, version = $4 WHERE id = $1")
                .bind(to_db(id))
                .bind(&fields.title)
                .bind(json(fields)?)
                .bind(version)
                .execute()
                .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    /// One recipe the person can see, deleted or not.
    pub async fn recipe(&self, user: UserId, id: u64) -> Result<Recipe> {
        let mut tx = conn()?.begin().await?;
        visible_recipe(&mut tx, user, id).await
    }

    pub async fn delete_recipe(&self, user: UserId, id: u64) -> Result<Recipe> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "recipe_head").await?;
        let mut found = visible_recipe(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query("UPDATE recipes SET title = '', data = '{}'::jsonb, deleted = true, version = $2 WHERE id = $1")
                .bind(to_db(id))
                .bind(version)
                .execute()
                .await?;
            super::meals::drop_meals_of_recipe(&mut tx, to_db(id)).await?;
            found.fields = RecipeFields::default();
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn recipes_since(&self, user: UserId, since: u64) -> Result<RecipesResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM recipe_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM recipes t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let recipes = rows.iter().map(recipe).collect::<Result<_>>()?;
        Ok(RecipesResponse {
            recipes,
            head: from_db(head),
        })
    }
}
