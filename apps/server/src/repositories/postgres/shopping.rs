//! Storage of shopping lists and their items.

use super::pantry::{ensure_pantry, staple_keys};
use super::recipes::visible_recipe;
use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::pantry::staple_key;
use crate::protocol::shopping::{
    AddRecipe, AddRecipeResponse, CreateShoppingItem, CreateShoppingList, ItemFields, ShoppingItem,
    ShoppingItemsResponse, ShoppingList, ShoppingListsResponse,
};

/// Whether the caller `$1` made a list `t`, or owns its household.
const CAN_DELETE: &str = "(t.owner_id = $1 OR (t.household_id IS NOT NULL AND EXISTS (
        SELECT 1 FROM household_members m
        WHERE m.household_id = t.household_id AND m.user_id = $1 AND m.is_owner)))";

fn list_columns() -> String {
    format!("t.id, t.household_id, t.name, t.deleted, t.version, {CAN_DELETE} AS can_delete")
}

const ITEM_COLUMNS: &str = "t.id, t.household_id, t.list_id, t.name, t.amount, t.unit, t.ticked, t.shop, t.deleted, t.version";

fn list(row: &PgRow) -> core::result::Result<ShoppingList, laravel::db::sqlx::Error> {
    Ok(ShoppingList {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        name: row.try_get("name")?,
        can_delete: row.try_get("can_delete")?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn item(row: &PgRow) -> core::result::Result<ShoppingItem, laravel::db::sqlx::Error> {
    Ok(ShoppingItem {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: ItemFields {
            list: from_db(row.try_get("list_id")?),
            name: row.try_get("name")?,
            amount: row.try_get("amount")?,
            unit: row.try_get("unit")?,
            ticked: row.try_get("ticked")?,
            shop: row.try_get("shop")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

pub(super) async fn visible_list(
    connection: &mut Tx<'_>,
    user: UserId,
    id: u64,
    lock: bool,
) -> Result<ShoppingList> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {} FROM shopping_lists t WHERE t.id = $2 AND {VISIBLE_TO}{}",
            list_columns(),
            if lock { " FOR UPDATE OF t" } else { "" }
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchShopping)?;
    Ok(list(&row)?)
}

async fn visible_item(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<ShoppingItem> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {ITEM_COLUMNS} FROM shopping_items t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchShopping)?;
    Ok(item(&row)?)
}

/// An item may only be on a list that is there and of the item's own space.
async fn check_list(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    list_id: u64,
) -> Result<()> {
    match visible_list(connection, user, list_id, false).await {
        Ok(found) if !found.deleted && found.space == space => Ok(()),
        Ok(_) | Err(StoreError::NoSuchShopping) => Err(StoreError::InvalidList),
        Err(other) => Err(other),
    }
}

impl Repository {
    /// Creates the list for `user`; the same key again returns the first.
    pub async fn create_shopping_list(
        &self,
        user: UserId,
        new: &CreateShoppingList,
    ) -> Result<ShoppingList> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "shopping_list_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {} FROM shopping_list_keys k
                 JOIN shopping_lists t ON t.id = k.list_id WHERE k.user_id = $1 AND k.key = $2",
                list_columns()
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(list(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO shopping_lists AS t (owner_id, household_id, name, version)
                 VALUES ($1, $2, $3, $4) RETURNING {}",
                list_columns()
            )))
            .bind(me)
            .bind(household)
            .bind(&new.name)
            .bind(version)
            .fetch_one()
            .await?;
        let created = list(&row)?;
        tx.query("INSERT INTO shopping_list_keys (user_id, key, list_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn rename_shopping_list(
        &self,
        user: UserId,
        id: u64,
        name: &str,
    ) -> Result<ShoppingList> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "shopping_list_head").await?;
        let mut found = visible_list(&mut tx, user, id, true).await?;
        if found.deleted {
            return Err(StoreError::NoSuchShopping);
        }
        if found.name != name {
            tx.query("UPDATE shopping_lists SET name = $2, version = $3 WHERE id = $1")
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

    /// Deletes a list and its items, leaving empty records. Only whoever made
    /// the list or owns its household ([`StoreError::NotUploader`]).
    pub async fn delete_shopping_list(&self, user: UserId, id: u64) -> Result<ShoppingList> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "shopping_list_head").await?;
        let mut found = visible_list(&mut tx, user, id, true).await?;
        if found.deleted {
            return Ok(found);
        }
        if !found.can_delete {
            return Err(StoreError::NotUploader);
        }
        let items = tx
            .query("SELECT id FROM shopping_items WHERE list_id = $1 AND NOT deleted ORDER BY id")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &items {
            let item_id: i64 = row.try_get("id")?;
            let item_version = next_version(&mut tx, "shopping_item_head").await?;
            tx.query(
                "UPDATE shopping_items SET name = '', amount = NULL, unit = NULL, ticked = false, shop = NULL,
                 deleted = true, version = $2 WHERE id = $1",
            )
            .bind(item_id)
            .bind(item_version)
            .execute()
            .await?;
        }
        tx.query("UPDATE shopping_lists SET name = '', deleted = true, version = $2 WHERE id = $1")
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

    pub async fn shopping_lists_since(
        &self,
        user: UserId,
        since: u64,
    ) -> Result<ShoppingListsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM shopping_list_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {} FROM shopping_lists t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version",
                list_columns()
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let lists = rows
            .iter()
            .map(list)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ShoppingListsResponse {
            lists,
            head: from_db(head),
        })
    }

    /// Creates the item for `user`; the same key again returns the first.
    /// [`StoreError::InvalidList`] for a list of another space or one that is gone.
    pub async fn create_shopping_item(
        &self,
        user: UserId,
        new: &CreateShoppingItem,
    ) -> Result<ShoppingItem> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "shopping_item_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ITEM_COLUMNS} FROM shopping_item_keys k
                 JOIN shopping_items t ON t.id = k.item_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(item(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_list(&mut tx, user, new.space, new.fields.list).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO shopping_items AS t (owner_id, household_id, list_id, name, amount, unit, ticked, shop, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING {ITEM_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(to_db(f.list))
            .bind(&f.name)
            .bind(f.amount)
            .bind(&f.unit)
            .bind(f.ticked)
            .bind(&f.shop)
            .bind(version)
            .fetch_one()
            .await?;
        let created = item(&row)?;
        tx.query("INSERT INTO shopping_item_keys (user_id, key, item_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Replaces the fields of an item. It stays on its list.
    pub async fn update_shopping_item(
        &self,
        user: UserId,
        id: u64,
        fields: &ItemFields,
    ) -> Result<ShoppingItem> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "shopping_item_head").await?;
        let mut found = visible_item(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchShopping);
        }
        if found.fields.list != fields.list {
            return Err(StoreError::InvalidList);
        }
        if found.fields != *fields {
            tx.query(
                "UPDATE shopping_items SET name = $2, amount = $3, unit = $4, ticked = $5,
                 shop = $6, version = $7 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.name)
            .bind(fields.amount)
            .bind(&fields.unit)
            .bind(fields.ticked)
            .bind(&fields.shop)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_shopping_item(&self, user: UserId, id: u64) -> Result<ShoppingItem> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "shopping_item_head").await?;
        let mut found = visible_item(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query(
                "UPDATE shopping_items SET name = '', amount = NULL, unit = NULL, ticked = false, shop = NULL,
                 deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            let list_id = found.fields.list;
            found.fields = ItemFields {
                list: list_id,
                ..ItemFields::default()
            };
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn shopping_items_since(
        &self,
        user: UserId,
        since: u64,
    ) -> Result<ShoppingItemsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM shopping_item_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ITEM_COLUMNS} FROM shopping_items t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let items = rows
            .iter()
            .map(item)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ShoppingItemsResponse {
            items,
            head: from_db(head),
        })
    }

    /// Puts the ingredients of a recipe on a list, scaled to `servings`. A
    /// line merges into an open line of the same name and unit (see
    /// [`ItemFields::merges_with`]); the list is locked for the whole step, so
    /// two people adding at once both count.
    pub async fn add_recipe_to_list(
        &self,
        user: UserId,
        list_id: u64,
        request: &AddRecipe,
    ) -> Result<AddRecipeResponse> {
        let mut tx = conn()?.begin().await?;
        let target = visible_list(&mut tx, user, list_id, true).await?;
        if target.deleted {
            return Err(StoreError::NoSuchShopping);
        }
        let recipe = visible_recipe(&mut tx, user, request.recipe).await?;
        if recipe.deleted {
            return Err(StoreError::NoSuchRecipe);
        }
        let factor = match (request.servings, recipe.fields.servings) {
            (Some(want), Some(have)) if have > 0 => f64::from(want) / f64::from(have),
            _ => 1.0,
        };
        let report = put_recipes(
            &mut tx,
            user,
            &target,
            &[(recipe.fields.ingredient_groups, factor)],
            request.language.as_deref(),
        )
        .await?;
        tx.commit().await?;
        Ok(report)
    }
}

/// Puts the ingredients of recipes on a list, each scaled by its factor, merged
/// into open lines and with the pantry's staples left off. The list row must
/// be locked by the caller.
pub(super) async fn put_recipes(
    tx: &mut Tx<'_>,
    user: UserId,
    target: &ShoppingList,
    recipes: &[(Vec<crate::protocol::recipe::IngredientGroup>, f64)],
    language: Option<&str>,
) -> Result<AddRecipeResponse> {
    let list_id = target.id;
    let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ITEM_COLUMNS} FROM shopping_items t
                 WHERE t.list_id = $2 AND NOT t.deleted AND {VISIBLE_TO} ORDER BY t.id FOR UPDATE OF t"
            )))
            .bind(to_db(user.0))
            .bind(to_db(list_id))
            .fetch_all()
            .await?;
    let mut lines = rows
        .iter()
        .map(|row| item(row).map(|i| (i, false)))
        .collect::<core::result::Result<Vec<_>, _>>()?;
    let household = household_of(tx, user, target.space).await?;
    let pantry = ensure_pantry(tx, user, target.space, language).await?;
    let staples = staple_keys(tx, pantry).await?;
    let mut skipped: Vec<String> = Vec::new();
    let mut added = 0;
    let mut merged = 0;
    let every: Vec<(crate::protocol::recipe::Ingredient, f64)> = recipes
        .iter()
        .flat_map(|(groups, factor)| {
            groups
                .iter()
                .flat_map(|g| g.ingredients.iter().cloned())
                .map(move |i| (i, *factor))
        })
        .collect();
    for (ingredient, factor) in &every {
        if staples.contains(&staple_key(&ingredient.name)) {
            let name = ingredient
                .name
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !skipped.contains(&name) {
                skipped.push(name);
            }
            continue;
        }
        let mut wanted = ItemFields {
            list: list_id,
            name: ingredient.name.clone(),
            amount: ingredient.amount.map(|a| a * *factor),
            unit: ingredient.unit.clone(),
            ticked: false,
            shop: None,
        };
        if wanted.tidy().is_err() {
            continue;
        }
        if let Some((line, changed)) = lines
            .iter_mut()
            .find(|(line, _)| !line.deleted && line.fields.merges_with(&wanted))
        {
            line.fields.absorb(&wanted);
            *changed = true;
            merged += 1;
        } else {
            let version = next_version(tx, "shopping_item_head").await?;
            let row = tx
                    .query(AssertSqlSafe(format!(
                        "INSERT INTO shopping_items AS t (owner_id, household_id, list_id, name, amount, unit, ticked, version)
                         VALUES ($1, $2, $3, $4, $5, $6, false, $7) RETURNING {ITEM_COLUMNS}"
                    )))
                    .bind(to_db(user.0))
                    .bind(household)
                    .bind(to_db(list_id))
                    .bind(&wanted.name)
                    .bind(wanted.amount)
                    .bind(&wanted.unit)
                    .bind(version)
                    .fetch_one()
                    .await?;
            lines.push((item(&row)?, false));
            added += 1;
        }
    }
    for (line, changed) in &lines {
        if *changed {
            let version = next_version(tx, "shopping_item_head").await?;
            tx.query("UPDATE shopping_items SET amount = $2, version = $3 WHERE id = $1")
                .bind(to_db(line.id))
                .bind(line.fields.amount)
                .bind(version)
                .execute()
                .await?;
        }
    }
    Ok(AddRecipeResponse {
        added,
        merged,
        skipped,
    })
}
