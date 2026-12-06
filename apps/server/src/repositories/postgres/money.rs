//! Storage of expenses, their categories and the currency of a space.

use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::money::{
    CreateExpense, CreateExpenseCategory, DEFAULT_CURRENCY, Expense, ExpenseCategoriesResponse,
    ExpenseCategory, ExpenseFields, ExpensesResponse,
};

const CATEGORY_COLUMNS: &str = "t.id, t.household_id, t.name, t.deleted, t.version";
const EXPENSE_COLUMNS: &str =
    "t.id, t.household_id, t.amount_cents, t.day, t.category_id, t.note, t.deleted, t.version";

fn category(row: &PgRow) -> core::result::Result<ExpenseCategory, laravel::db::sqlx::Error> {
    Ok(ExpenseCategory {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        name: row.try_get("name")?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn expense(row: &PgRow) -> core::result::Result<Expense, laravel::db::sqlx::Error> {
    let category: Option<i64> = row.try_get("category_id")?;
    Ok(Expense {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: ExpenseFields {
            amount: row.try_get("amount_cents")?,
            day: row.try_get("day")?,
            category: category.map(from_db),
            note: row.try_get("note")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

async fn visible_category(
    connection: &mut Tx<'_>,
    user: UserId,
    id: u64,
) -> Result<ExpenseCategory> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {CATEGORY_COLUMNS} FROM expense_categories t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(category(&row)?)
}

async fn visible_expense(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Expense> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {EXPENSE_COLUMNS} FROM expenses t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(expense(&row)?)
}

/// A category of an expense must be there and of the expense's own space.
async fn check_category(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    wanted: Option<u64>,
) -> Result<()> {
    let Some(id) = wanted else { return Ok(()) };
    match visible_category(connection, user, id).await {
        Ok(found) if !found.deleted && found.space == space => Ok(()),
        Ok(_) | Err(StoreError::NoSuchMoney) => Err(StoreError::InvalidExpense),
        Err(other) => Err(other),
    }
}

impl Repository {
    /// Creates the category for `user`; the same key again returns the first.
    pub async fn create_expense_category(
        &self,
        user: UserId,
        new: &CreateExpenseCategory,
    ) -> Result<ExpenseCategory> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "expense_category_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {CATEGORY_COLUMNS} FROM expense_category_keys k
                 JOIN expense_categories t ON t.id = k.category_id
                 WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(category(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO expense_categories AS t (owner_id, household_id, name, version)
                 VALUES ($1, $2, $3, $4) RETURNING {CATEGORY_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&new.name)
            .bind(version)
            .fetch_one()
            .await?;
        let created = category(&row)?;
        tx.query(
            "INSERT INTO expense_category_keys (user_id, key, category_id) VALUES ($1, $2, $3)",
        )
        .bind(me)
        .bind(new.key)
        .bind(to_db(created.id))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn rename_expense_category(
        &self,
        user: UserId,
        id: u64,
        name: &str,
    ) -> Result<ExpenseCategory> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "expense_category_head").await?;
        let mut found = visible_category(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        if found.name != name {
            tx.query("UPDATE expense_categories SET name = $2, version = $3 WHERE id = $1")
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

    /// Deletes a category; its expenses stay, without a category.
    pub async fn delete_expense_category(&self, user: UserId, id: u64) -> Result<ExpenseCategory> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "expense_category_head").await?;
        let mut found = visible_category(&mut tx, user, id).await?;
        if found.deleted {
            return Ok(found);
        }
        let rows = tx
            .query("SELECT id FROM expenses WHERE category_id = $1 AND NOT deleted ORDER BY id")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &rows {
            let expense_id: i64 = row.try_get("id")?;
            let expense_version = next_version(&mut tx, "expense_head").await?;
            tx.query("UPDATE expenses SET category_id = NULL, version = $2 WHERE id = $1")
                .bind(expense_id)
                .bind(expense_version)
                .execute()
                .await?;
        }
        tx.query(
            "UPDATE expense_categories SET name = '', deleted = true, version = $2 WHERE id = $1",
        )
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

    pub async fn expense_categories_since(
        &self,
        user: UserId,
        since: u64,
    ) -> Result<ExpenseCategoriesResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM expense_category_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {CATEGORY_COLUMNS} FROM expense_categories t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let categories = rows
            .iter()
            .map(category)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ExpenseCategoriesResponse {
            categories,
            head: from_db(head),
        })
    }

    /// Creates the expense for `user`; the same key again returns the first.
    /// [`StoreError::InvalidExpense`] for a category of another space or one
    /// that is gone.
    pub async fn create_expense(&self, user: UserId, new: &CreateExpense) -> Result<Expense> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "expense_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {EXPENSE_COLUMNS} FROM expense_keys k
                 JOIN expenses t ON t.id = k.expense_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(expense(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_category(&mut tx, user, new.space, new.fields.category).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO expenses AS t (owner_id, household_id, amount_cents, day, category_id, note, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {EXPENSE_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(f.amount)
            .bind(&f.day)
            .bind(f.category.map(to_db))
            .bind(&f.note)
            .bind(version)
            .fetch_one()
            .await?;
        let created = expense(&row)?;
        tx.query("INSERT INTO expense_keys (user_id, key, expense_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn update_expense(
        &self,
        user: UserId,
        id: u64,
        fields: &ExpenseFields,
    ) -> Result<Expense> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "expense_head").await?;
        let mut found = visible_expense(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        check_category(&mut tx, user, found.space, fields.category).await?;
        if found.fields != *fields {
            tx.query(
                "UPDATE expenses SET amount_cents = $2, day = $3, category_id = $4, note = $5,
                 version = $6 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(fields.amount)
            .bind(&fields.day)
            .bind(fields.category.map(to_db))
            .bind(&fields.note)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_expense(&self, user: UserId, id: u64) -> Result<Expense> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "expense_head").await?;
        let mut found = visible_expense(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query(
                "UPDATE expenses SET amount_cents = 0, day = '', category_id = NULL, note = '',
                 deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = ExpenseFields::default();
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn expenses_since(&self, user: UserId, since: u64) -> Result<ExpensesResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM expense_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {EXPENSE_COLUMNS} FROM expenses t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let expenses = rows
            .iter()
            .map(expense)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ExpensesResponse {
            expenses,
            head: from_db(head),
        })
    }

    /// The currency of a space; the euro until one is set.
    pub async fn currency(&self, user: UserId, space: TaskSpace) -> Result<String> {
        let mut tx = conn()?.begin().await?;
        let household = household_of(&mut tx, user, space).await?;
        let row = tx
            .query(
                "SELECT currency FROM money_currencies
                 WHERE (household_id IS NOT NULL AND household_id = $1)
                    OR (household_id IS NULL AND $1::BIGINT IS NULL AND owner_id = $2)",
            )
            .bind(household)
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => row.try_get("currency")?,
            None => DEFAULT_CURRENCY.to_owned(),
        })
    }

    pub async fn set_currency(
        &self,
        user: UserId,
        space: TaskSpace,
        currency: &str,
    ) -> Result<String> {
        let mut tx = conn()?.begin().await?;
        let household = household_of(&mut tx, user, space).await?;
        match household {
            Some(id) => {
                tx.query(
                    "INSERT INTO money_currencies (household_id, currency) VALUES ($1, $2)
                     ON CONFLICT (household_id) WHERE household_id IS NOT NULL
                     DO UPDATE SET currency = EXCLUDED.currency",
                )
                .bind(id)
                .bind(currency)
                .execute()
                .await?;
            }
            None => {
                tx.query(
                    "INSERT INTO money_currencies (owner_id, currency) VALUES ($1, $2)
                     ON CONFLICT (owner_id) WHERE owner_id IS NOT NULL
                     DO UPDATE SET currency = EXCLUDED.currency",
                )
                .bind(to_db(user.0))
                .bind(currency)
                .execute()
                .await?;
            }
        }
        tx.commit().await?;
        Ok(currency.to_owned())
    }
}
