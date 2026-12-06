//! Storage of meal plans and the recipes in their slots.

use super::recipes::visible_recipe;
use super::shopping::{put_recipes, visible_list};
use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::meal::{
    AddPlanToList, CreateMeal, CreateMealPlan, Meal, MealFields, MealPlan, MealPlansResponse,
    MealsResponse, check_range, is_after,
};
use crate::protocol::shopping::AddRecipeResponse;

const PLAN_COLUMNS: &str = "t.id, t.household_id, t.name, t.deleted, t.version";
const MEAL_COLUMNS: &str = "t.id, t.household_id, t.plan_id, t.day, t.slot, t.recipe_id, t.servings, t.leftover_of, t.deleted, t.version";

fn plan(row: &PgRow) -> core::result::Result<MealPlan, laravel::db::sqlx::Error> {
    Ok(MealPlan {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        name: row.try_get("name")?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn meal(row: &PgRow) -> core::result::Result<Meal, laravel::db::sqlx::Error> {
    let servings: i32 = row.try_get("servings")?;
    let leftover_of: Option<i64> = row.try_get("leftover_of")?;
    Ok(Meal {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: MealFields {
            plan: from_db(row.try_get("plan_id")?),
            day: row.try_get("day")?,
            slot: row.try_get("slot")?,
            recipe: from_db(row.try_get("recipe_id")?),
            servings: u32::try_from(servings).unwrap_or(0),
            leftover_of: leftover_of.map(from_db),
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

async fn visible_plan(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<MealPlan> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {PLAN_COLUMNS} FROM meal_plans t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMeal)?;
    Ok(plan(&row)?)
}

async fn visible_meal(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Meal> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {MEAL_COLUMNS} FROM meal_entries t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMeal)?;
    Ok(meal(&row)?)
}

/// A meal needs a plan that is there and a recipe that is there, both of the
/// meal's own space: a household plan only holds that household's recipes.
async fn check_parts(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    fields: &MealFields,
) -> Result<()> {
    match visible_plan(connection, user, fields.plan).await {
        Ok(found) if !found.deleted && found.space == space => {}
        Ok(_) | Err(StoreError::NoSuchMeal) => return Err(StoreError::InvalidMeal),
        Err(other) => return Err(other),
    }
    match visible_recipe(connection, user, fields.recipe).await {
        Ok(found) if !found.deleted && found.space == space => Ok(()),
        Ok(_) | Err(StoreError::NoSuchRecipe) => Err(StoreError::InvalidMeal),
        Err(other) => Err(other),
    }
}

/// The rules of meal prep for the meal being saved (`me` is its id once it
/// exists): a leftover points at a cooking meal of the same plan and recipe
/// that comes strictly before it and is no leftover itself; a cooking meal
/// keeps its recipe, and stays before all its leftovers, while it has any.
async fn check_prep(
    connection: &mut Tx<'_>,
    user: UserId,
    fields: &MealFields,
    me: Option<u64>,
) -> Result<()> {
    if let Some(cooking_id) = fields.leftover_of {
        if me == Some(cooking_id) {
            return Err(StoreError::MealPrep);
        }
        let cooking = match visible_meal(connection, user, cooking_id).await {
            Ok(found) if !found.deleted => found,
            Ok(_) | Err(StoreError::NoSuchMeal) => return Err(StoreError::InvalidMeal),
            Err(other) => return Err(other),
        };
        let c = &cooking.fields;
        if c.plan != fields.plan
            || c.recipe != fields.recipe
            || c.leftover_of.is_some()
            || !is_after(&fields.day, &fields.slot, &c.day, &c.slot)
        {
            return Err(StoreError::MealPrep);
        }
        if let Some(id) = me {
            let has = connection
                .query("SELECT 1 FROM meal_entries WHERE leftover_of = $1 AND NOT deleted LIMIT 1")
                .bind(to_db(id))
                .fetch_optional()
                .await?;
            if has.is_some() {
                return Err(StoreError::MealPrep);
            }
        }
    } else if let Some(id) = me {
        let rows = connection
            .query(
                "SELECT day, slot, recipe_id FROM meal_entries
                 WHERE leftover_of = $1 AND NOT deleted",
            )
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &rows {
            let (day, slot): (String, String) = (row.try_get("day")?, row.try_get("slot")?);
            let recipe: i64 = row.try_get("recipe_id")?;
            let recipe: u64 = from_db(recipe);
            if recipe != fields.recipe || !is_after(&day, &slot, &fields.day, &fields.slot) {
                return Err(StoreError::MealPrep);
            }
        }
    }
    Ok(())
}

/// Turns the leftovers of a meal into normal meals.
async fn release_leftovers(connection: &mut Tx<'_>, cooking: i64) -> Result<()> {
    let rows = connection
        .query("SELECT id FROM meal_entries WHERE leftover_of = $1 AND NOT deleted ORDER BY id")
        .bind(cooking)
        .fetch_all()
        .await?;
    for row in &rows {
        let id: i64 = row.try_get("id")?;
        let version = next_version(connection, "meal_entry_head").await?;
        connection
            .query("UPDATE meal_entries SET leftover_of = NULL, version = $2 WHERE id = $1")
            .bind(id)
            .bind(version)
            .execute()
            .await?;
    }
    Ok(())
}

/// Empties the meals of a recipe that was deleted.
pub(super) async fn drop_meals_of_recipe(connection: &mut Tx<'_>, recipe: i64) -> Result<()> {
    let rows = connection
        .query("SELECT id FROM meal_entries WHERE recipe_id = $1 AND NOT deleted ORDER BY id")
        .bind(recipe)
        .fetch_all()
        .await?;
    for row in &rows {
        let id: i64 = row.try_get("id")?;
        let version = next_version(connection, "meal_entry_head").await?;
        connection
            .query(
                "UPDATE meal_entries SET day = '', slot = '', servings = 0, leftover_of = NULL, deleted = true,
                 version = $2 WHERE id = $1",
            )
            .bind(id)
            .bind(version)
            .execute()
            .await?;
    }
    Ok(())
}

impl Repository {
    /// Creates the plan for `user`; the same key again returns the first.
    pub async fn create_meal_plan(&self, user: UserId, new: &CreateMealPlan) -> Result<MealPlan> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "meal_plan_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {PLAN_COLUMNS} FROM meal_plan_keys k
                 JOIN meal_plans t ON t.id = k.plan_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(plan(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO meal_plans AS t (owner_id, household_id, name, version)
                 VALUES ($1, $2, $3, $4) RETURNING {PLAN_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&new.name)
            .bind(version)
            .fetch_one()
            .await?;
        let created = plan(&row)?;
        tx.query("INSERT INTO meal_plan_keys (user_id, key, plan_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn rename_meal_plan(&self, user: UserId, id: u64, name: &str) -> Result<MealPlan> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "meal_plan_head").await?;
        let mut found = visible_plan(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMeal);
        }
        if found.name != name {
            tx.query("UPDATE meal_plans SET name = $2, version = $3 WHERE id = $1")
                .bind(to_db(id))
                .bind(name)
                .bind(version)
                .execute()
                .await?;
            found.name = name.to_owned();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    /// Deletes a plan and its meals, leaving empty records.
    pub async fn delete_meal_plan(&self, user: UserId, id: u64) -> Result<MealPlan> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "meal_plan_head").await?;
        let mut found = visible_plan(&mut tx, user, id).await?;
        if found.deleted {
            return Ok(found);
        }
        let rows = tx
            .query("SELECT id FROM meal_entries WHERE plan_id = $1 AND NOT deleted ORDER BY id")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &rows {
            let meal_id: i64 = row.try_get("id")?;
            let meal_version = next_version(&mut tx, "meal_entry_head").await?;
            tx.query(
                "UPDATE meal_entries SET day = '', slot = '', servings = 0, leftover_of = NULL, deleted = true,
                 version = $2 WHERE id = $1",
            )
            .bind(meal_id)
            .bind(meal_version)
            .execute()
            .await?;
        }
        tx.query("UPDATE meal_plans SET name = '', deleted = true, version = $2 WHERE id = $1")
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
        found.name = String::new();
        found.deleted = true;
        found.version = from_db(version);
        tx.commit().await?;
        Ok(found)
    }

    pub async fn meal_plans_since(&self, user: UserId, since: u64) -> Result<MealPlansResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM meal_plan_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {PLAN_COLUMNS} FROM meal_plans t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let plans = rows
            .iter()
            .map(plan)
            .collect::<core::result::Result<_, _>>()?;
        Ok(MealPlansResponse {
            plans,
            head: from_db(head),
        })
    }

    /// Creates the meal for `user`; the same key again returns the first.
    /// [`StoreError::InvalidMeal`] for a plan or recipe of another space or
    /// one that is gone.
    pub async fn create_meal(&self, user: UserId, new: &CreateMeal) -> Result<Meal> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "meal_entry_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {MEAL_COLUMNS} FROM meal_entry_keys k
                 JOIN meal_entries t ON t.id = k.entry_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(meal(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_parts(&mut tx, user, new.space, &new.fields).await?;
        check_prep(&mut tx, user, &new.fields, None).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO meal_entries AS t (owner_id, household_id, plan_id, day, slot, recipe_id, servings, leftover_of, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING {MEAL_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(to_db(f.plan))
            .bind(&f.day)
            .bind(&f.slot)
            .bind(to_db(f.recipe))
            .bind(i32::try_from(f.servings).unwrap_or(i32::MAX))
            .bind(f.leftover_of.map(to_db))
            .bind(version)
            .fetch_one()
            .await?;
        let created = meal(&row)?;
        tx.query("INSERT INTO meal_entry_keys (user_id, key, entry_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Replaces day, slot, recipe and servings of a meal. It stays in its plan.
    pub async fn update_meal(&self, user: UserId, id: u64, fields: &MealFields) -> Result<Meal> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "meal_entry_head").await?;
        let mut found = visible_meal(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMeal);
        }
        if found.fields.plan != fields.plan {
            return Err(StoreError::InvalidMeal);
        }
        check_parts(&mut tx, user, found.space, fields).await?;
        check_prep(&mut tx, user, fields, Some(id)).await?;
        if found.fields != *fields {
            tx.query(
                "UPDATE meal_entries SET day = $2, slot = $3, recipe_id = $4, servings = $5,
                 leftover_of = $6, version = $7 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.day)
            .bind(&fields.slot)
            .bind(to_db(fields.recipe))
            .bind(i32::try_from(fields.servings).unwrap_or(i32::MAX))
            .bind(fields.leftover_of.map(to_db))
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_meal(&self, user: UserId, id: u64) -> Result<Meal> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "meal_entry_head").await?;
        let mut found = visible_meal(&mut tx, user, id).await?;
        if !found.deleted {
            release_leftovers(&mut tx, to_db(id)).await?;
            tx.query(
                "UPDATE meal_entries SET day = '', slot = '', servings = 0, leftover_of = NULL, deleted = true,
                 version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            let (plan_id, recipe) = (found.fields.plan, found.fields.recipe);
            found.fields = MealFields {
                plan: plan_id,
                recipe,
                ..MealFields::default()
            };
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn meals_since(&self, user: UserId, since: u64) -> Result<MealsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM meal_entry_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {MEAL_COLUMNS} FROM meal_entries t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let meals = rows
            .iter()
            .map(meal)
            .collect::<core::result::Result<_, _>>()?;
        Ok(MealsResponse {
            meals,
            head: from_db(head),
        })
    }

    /// Puts the recipes planned from `from` to `to` on a list, scaled to the
    /// servings of each meal. [`StoreError::EmptyRange`] when nothing is
    /// planned in the range.
    pub async fn add_plan_to_list(
        &self,
        user: UserId,
        plan_id: u64,
        request: &AddPlanToList,
    ) -> Result<AddRecipeResponse> {
        check_range(&request.from, &request.to).map_err(|_| StoreError::EmptyRange)?;
        let mut tx = conn()?.begin().await?;
        let target = visible_list(&mut tx, user, request.list, true).await?;
        if target.deleted {
            return Err(StoreError::NoSuchShopping);
        }
        let found = visible_plan(&mut tx, user, plan_id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMeal);
        }
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {MEAL_COLUMNS} FROM meal_entries t
                 WHERE t.plan_id = $2 AND NOT t.deleted AND t.day >= $3 AND t.day <= $4
                 AND {VISIBLE_TO} ORDER BY t.day, t.slot, t.id"
            )))
            .bind(to_db(user.0))
            .bind(to_db(plan_id))
            .bind(&request.from)
            .bind(&request.to)
            .fetch_all()
            .await?;
        if rows.is_empty() {
            return Err(StoreError::EmptyRange);
        }
        let batches = tx
            .query(
                "SELECT leftover_of, SUM(servings)::BIGINT AS total FROM meal_entries
                 WHERE plan_id = $1 AND NOT deleted AND leftover_of IS NOT NULL
                 GROUP BY leftover_of",
            )
            .bind(to_db(plan_id))
            .fetch_all()
            .await?;
        let mut extra: std::collections::HashMap<u64, u64> = std::collections::HashMap::new();
        for row in &batches {
            let (cooking, total): (i64, i64) = (row.try_get("leftover_of")?, row.try_get("total")?);
            extra.insert(from_db(cooking), u64::try_from(total).unwrap_or(0));
        }
        let mut recipes = Vec::new();
        for row in &rows {
            let planned = meal(row)?;
            // A leftover buys nothing: its batch is bought on the cooking meal.
            if planned.fields.leftover_of.is_some() {
                continue;
            }
            let servings = f64::from(planned.fields.servings)
                + extra.get(&planned.id).copied().unwrap_or(0) as f64;
            let recipe = visible_recipe(&mut tx, user, planned.fields.recipe).await?;
            if recipe.deleted {
                continue;
            }
            let factor = match recipe.fields.servings {
                Some(have) if have > 0 => servings / f64::from(have),
                _ => 1.0,
            };
            recipes.push((recipe.fields.ingredient_groups, factor));
        }
        if recipes.is_empty() {
            return Err(StoreError::EmptyRange);
        }
        let report = put_recipes(
            &mut tx,
            user,
            &target,
            &recipes,
            request.language.as_deref(),
        )
        .await?;
        tx.commit().await?;
        Ok(report)
    }
}
