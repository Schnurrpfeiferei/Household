//! Storage of bills, savings goals and their deposits.

use super::money::{check_category, make_expense, split_json};
use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::money::{
    Bill, BillFields, BillsResponse, CreateBill, CreateExpense, CreateSavingEntry,
    CreateSavingGoal, ExpenseFields, Paid, PayBill, Repeat, SavingEntriesResponse, SavingEntry,
    SavingEntryFields, SavingGoal, SavingGoalFields, SavingGoalsResponse, next_due,
};

const BILL_COLUMNS: &str = "t.id, t.household_id, t.name, t.amount_cents, t.due, t.anchor, t.repeat, t.category_id, t.last_payer, t.last_split::text AS last_split, t.deleted, t.version";
const GOAL_COLUMNS: &str =
    "t.id, t.household_id, t.name, t.target_cents, t.target_day, t.deleted, t.version";
const ENTRY_COLUMNS: &str =
    "t.id, t.household_id, t.goal_id, t.amount_cents, t.day, t.note, t.deleted, t.version";

fn repeat_text(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Once => "once",
        Repeat::Weekly => "weekly",
        Repeat::Monthly => "monthly",
        Repeat::Quarterly => "quarterly",
        Repeat::Yearly => "yearly",
    }
}

fn repeat_of(text: &str) -> Repeat {
    match text {
        "weekly" => Repeat::Weekly,
        "monthly" => Repeat::Monthly,
        "quarterly" => Repeat::Quarterly,
        "yearly" => Repeat::Yearly,
        _ => Repeat::Once,
    }
}

fn bill(row: &PgRow) -> core::result::Result<Bill, laravel::db::sqlx::Error> {
    let category: Option<i64> = row.try_get("category_id")?;
    let payer: Option<i64> = row.try_get("last_payer")?;
    let split: Option<String> = row.try_get("last_split")?;
    let split = split
        .map(|text| serde_json::from_str(&text))
        .transpose()
        .map_err(|error| laravel::db::sqlx::Error::Decode(Box::new(error)))?;
    let repeat: String = row.try_get("repeat")?;
    let anchor: i16 = row.try_get("anchor")?;
    Ok(Bill {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: BillFields {
            name: row.try_get("name")?,
            amount: row.try_get("amount_cents")?,
            due: row.try_get("due")?,
            repeat: repeat_of(&repeat),
            category: category.map(from_db),
        },
        anchor: u32::try_from(anchor).unwrap_or(1),
        last_payer: payer.map(from_db),
        last_split: split,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn goal(row: &PgRow) -> core::result::Result<SavingGoal, laravel::db::sqlx::Error> {
    Ok(SavingGoal {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: SavingGoalFields {
            name: row.try_get("name")?,
            target: row.try_get("target_cents")?,
            date: row.try_get("target_day")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn entry(row: &PgRow) -> core::result::Result<SavingEntry, laravel::db::sqlx::Error> {
    Ok(SavingEntry {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: SavingEntryFields {
            goal: from_db(row.try_get("goal_id")?),
            amount: row.try_get("amount_cents")?,
            day: row.try_get("day")?,
            note: row.try_get("note")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

async fn visible_bill(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Bill> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {BILL_COLUMNS} FROM bills t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(bill(&row)?)
}

async fn visible_goal(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<SavingGoal> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {GOAL_COLUMNS} FROM saving_goals t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(goal(&row)?)
}

async fn visible_entry(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<SavingEntry> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {ENTRY_COLUMNS} FROM saving_entries t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(entry(&row)?)
}

/// What a goal holds: deposits less withdrawals.
async fn saved(connection: &mut Tx<'_>, goal: u64) -> Result<i64> {
    let row = connection
        .query(
            "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT AS saved FROM saving_entries
             WHERE goal_id = $1 AND NOT deleted",
        )
        .bind(to_db(goal))
        .fetch_one()
        .await?;
    Ok(row.try_get("saved")?)
}

fn anchor_of(due: &str) -> i16 {
    due.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(1)
}

impl Repository {
    /// Creates the bill for `user`; the same key again returns the first.
    pub async fn create_bill(&self, user: UserId, new: &CreateBill) -> Result<Bill> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "bill_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {BILL_COLUMNS} FROM bill_keys k
                 JOIN bills t ON t.id = k.bill_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(bill(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_category(&mut tx, user, new.space, new.fields.category).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO bills AS t (owner_id, household_id, name, amount_cents, due, anchor, repeat, category_id, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING {BILL_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&f.name)
            .bind(f.amount)
            .bind(&f.due)
            .bind(anchor_of(&f.due))
            .bind(repeat_text(f.repeat))
            .bind(f.category.map(to_db))
            .bind(version)
            .fetch_one()
            .await?;
        let created = bill(&row)?;
        tx.query("INSERT INTO bill_keys (user_id, key, bill_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn update_bill(&self, user: UserId, id: u64, fields: &BillFields) -> Result<Bill> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "bill_head").await?;
        let mut found = visible_bill(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        check_category(&mut tx, user, found.space, fields.category).await?;
        if found.fields != *fields {
            tx.query(
                "UPDATE bills SET name = $2, amount_cents = $3, due = $4, anchor = $5, repeat = $6,
                 category_id = $7, version = $8 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.name)
            .bind(fields.amount)
            .bind(&fields.due)
            .bind(anchor_of(&fields.due))
            .bind(repeat_text(fields.repeat))
            .bind(fields.category.map(to_db))
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.anchor = u32::try_from(anchor_of(&fields.due)).unwrap_or(1);
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_bill(&self, user: UserId, id: u64) -> Result<Bill> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "bill_head").await?;
        let mut found = visible_bill(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query(
                "UPDATE bills SET name = '', amount_cents = 0, due = '', category_id = NULL,
                 last_payer = NULL, last_split = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = BillFields::default();
            found.last_payer = None;
            found.last_split = None;
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn bills_since(&self, user: UserId, since: u64) -> Result<BillsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM bill_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {BILL_COLUMNS} FROM bills t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let bills = rows
            .iter()
            .map(bill)
            .collect::<core::result::Result<_, _>>()?;
        Ok(BillsResponse {
            bills,
            head: from_db(head),
        })
    }

    /// Pays a bill in one step: the expense of its amount and category, on
    /// `pay.day`, and the due day moved on (or, for a bill that does not
    /// repeat, the bill removed). Paying again with the same key changes
    /// nothing and returns the same expense. The expense may already exist
    /// under that key: a device makes it as well, to show it offline.
    pub async fn pay_bill(&self, user: UserId, id: u64, pay: &PayBill) -> Result<Paid> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let mut found = visible_bill(&mut tx, user, id).await?;
        let paid_before = tx
            .query("SELECT 1 FROM bill_payments WHERE user_id = $1 AND key = $2")
            .bind(me)
            .bind(pay.key)
            .fetch_optional()
            .await?;
        let expense = make_expense(
            &mut tx,
            user,
            &CreateExpense {
                key: pay.key,
                space: found.space,
                fields: ExpenseFields {
                    amount: found.fields.amount,
                    day: pay.day.clone(),
                    category: found.fields.category,
                    note: found.fields.name.clone(),
                    payer: pay.payer,
                    split: pay.split.clone(),
                },
            },
        )
        .await?;
        if paid_before.is_some() {
            return Ok(Paid {
                bill: found,
                expense,
            });
        }
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        let version = next_version(&mut tx, "bill_head").await?;
        let anchor: i16 = tx
            .query("SELECT anchor FROM bills WHERE id = $1")
            .bind(to_db(id))
            .fetch_one()
            .await?
            .try_get("anchor")?;
        match next_due(
            &found.fields.due,
            u32::try_from(anchor).unwrap_or(1),
            found.fields.repeat,
        ) {
            Some(next) => {
                tx.query(
                    "UPDATE bills SET due = $2, last_payer = $3, last_split = $4::jsonb,
                     version = $5 WHERE id = $1",
                )
                .bind(to_db(id))
                .bind(&next)
                .bind(expense.fields.payer.map(to_db))
                .bind(split_json(&expense.fields)?)
                .bind(version)
                .execute()
                .await?;
                found.fields.due = next;
                found.last_payer = expense.fields.payer;
                found.last_split.clone_from(&expense.fields.split);
            }
            None => {
                tx.query(
                    "UPDATE bills SET name = '', amount_cents = 0, due = '', category_id = NULL,
                     last_payer = NULL, last_split = NULL, deleted = true, version = $2
                     WHERE id = $1",
                )
                .bind(to_db(id))
                .bind(version)
                .execute()
                .await?;
                found.fields = BillFields::default();
                found.last_payer = None;
                found.last_split = None;
                found.deleted = true;
            }
        }
        found.version = from_db(version);
        tx.query("INSERT INTO bill_payments (user_id, key, bill_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(pay.key)
            .bind(to_db(id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(Paid {
            bill: found,
            expense,
        })
    }

    pub async fn create_saving_goal(
        &self,
        user: UserId,
        new: &CreateSavingGoal,
    ) -> Result<SavingGoal> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "saving_goal_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {GOAL_COLUMNS} FROM saving_goal_keys k
                 JOIN saving_goals t ON t.id = k.goal_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(goal(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO saving_goals AS t (owner_id, household_id, name, target_cents, target_day, version)
                 VALUES ($1, $2, $3, $4, $5, $6) RETURNING {GOAL_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&f.name)
            .bind(f.target)
            .bind(&f.date)
            .bind(version)
            .fetch_one()
            .await?;
        let created = goal(&row)?;
        tx.query("INSERT INTO saving_goal_keys (user_id, key, goal_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn update_saving_goal(
        &self,
        user: UserId,
        id: u64,
        fields: &SavingGoalFields,
    ) -> Result<SavingGoal> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "saving_goal_head").await?;
        let mut found = visible_goal(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        if found.fields != *fields {
            tx.query(
                "UPDATE saving_goals SET name = $2, target_cents = $3, target_day = $4,
                 version = $5 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.name)
            .bind(fields.target)
            .bind(&fields.date)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    /// Deletes a goal and its deposits.
    pub async fn delete_saving_goal(&self, user: UserId, id: u64) -> Result<SavingGoal> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "saving_goal_head").await?;
        let mut found = visible_goal(&mut tx, user, id).await?;
        if found.deleted {
            return Ok(found);
        }
        let rows = tx
            .query("SELECT id FROM saving_entries WHERE goal_id = $1 AND NOT deleted ORDER BY id")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &rows {
            let entry_id: i64 = row.try_get("id")?;
            let entry_version = next_version(&mut tx, "saving_entry_head").await?;
            tx.query(
                "UPDATE saving_entries SET amount_cents = 0, day = '', note = '', deleted = true,
                 version = $2 WHERE id = $1",
            )
            .bind(entry_id)
            .bind(entry_version)
            .execute()
            .await?;
        }
        tx.query(
            "UPDATE saving_goals SET name = '', target_cents = 0, target_day = NULL, deleted = true,
             version = $2 WHERE id = $1",
        )
        .bind(to_db(id))
        .bind(version)
        .execute()
        .await?;
        found.fields = SavingGoalFields::default();
        found.deleted = true;
        found.version = from_db(version);
        tx.commit().await?;
        Ok(found)
    }

    pub async fn saving_goals_since(
        &self,
        user: UserId,
        since: u64,
    ) -> Result<SavingGoalsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM saving_goal_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {GOAL_COLUMNS} FROM saving_goals t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let goals = rows
            .iter()
            .map(goal)
            .collect::<core::result::Result<_, _>>()?;
        Ok(SavingGoalsResponse {
            goals,
            head: from_db(head),
        })
    }

    /// Adds a deposit or a withdrawal. [`StoreError::InvalidSaving`] for a goal
    /// of another space or one that is gone, or a withdrawal of more than the
    /// goal holds.
    pub async fn create_saving_entry(
        &self,
        user: UserId,
        new: &CreateSavingEntry,
    ) -> Result<SavingEntry> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "saving_entry_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ENTRY_COLUMNS} FROM saving_entry_keys k
                 JOIN saving_entries t ON t.id = k.entry_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(entry(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        match visible_goal(&mut tx, user, new.fields.goal).await {
            Ok(found) if !found.deleted && found.space == new.space => {}
            Ok(_) | Err(StoreError::NoSuchMoney) => return Err(StoreError::InvalidSaving),
            Err(other) => return Err(other),
        }
        if saved(&mut tx, new.fields.goal).await? + new.fields.amount < 0 {
            return Err(StoreError::InvalidSaving);
        }
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO saving_entries AS t (owner_id, household_id, goal_id, amount_cents, day, note, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {ENTRY_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(to_db(f.goal))
            .bind(f.amount)
            .bind(&f.day)
            .bind(&f.note)
            .bind(version)
            .fetch_one()
            .await?;
        let created = entry(&row)?;
        tx.query("INSERT INTO saving_entry_keys (user_id, key, entry_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Removes an entry from the history; refused when what remains would be
    /// less than nothing.
    pub async fn delete_saving_entry(&self, user: UserId, id: u64) -> Result<SavingEntry> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "saving_entry_head").await?;
        let mut found = visible_entry(&mut tx, user, id).await?;
        if !found.deleted {
            if saved(&mut tx, found.fields.goal).await? - found.fields.amount < 0 {
                return Err(StoreError::InvalidSaving);
            }
            tx.query(
                "UPDATE saving_entries SET amount_cents = 0, day = '', note = '', deleted = true,
                 version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = SavingEntryFields {
                goal: found.fields.goal,
                ..SavingEntryFields::default()
            };
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn saving_entries_since(
        &self,
        user: UserId,
        since: u64,
    ) -> Result<SavingEntriesResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM saving_entry_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ENTRY_COLUMNS} FROM saving_entries t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let entries = rows
            .iter()
            .map(entry)
            .collect::<core::result::Result<_, _>>()?;
        Ok(SavingEntriesResponse {
            entries,
            head: from_db(head),
        })
    }
}
