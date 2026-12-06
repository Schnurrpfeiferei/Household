//! Expenses, typed in by hand: an amount in whole cents, a day, a category and
//! a note. Expenses and their categories are personal or belong to a
//! household, like the other lists. A space has one currency.
//!
//! The server assigns every id and a create carries a random key that only
//! makes a retry safe. A deleted expense or category stays as an empty record
//! marked `deleted`, so that a device that was offline learns of it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::meal::is_day;
use crate::protocol::task::TaskSpace;

pub const EXPENSE_CATEGORIES_PATH: &str = "/api/expense-categories";
pub const EXPENSES_PATH: &str = "/api/expenses";
pub const MONEY_CURRENCY_PATH: &str = "/api/money/currency";

pub fn expense_category_path(category: u64) -> String {
    format!("{EXPENSE_CATEGORIES_PATH}/{category}")
}

pub fn expense_path(expense: u64) -> String {
    format!("{EXPENSES_PATH}/{expense}")
}

pub const MAX_CATEGORY_NAME_CHARS: usize = 100;
pub const MAX_NOTE_CHARS: usize = 500;
/// The largest amount of one expense: a billion in the major unit.
pub const MAX_AMOUNT_CENTS: i64 = 100_000_000_000;

/// The currencies a space may use. All have two decimals, so that an amount is
/// always whole cents.
pub const CURRENCIES: &[&str] = &[
    "EUR", "USD", "GBP", "CHF", "SEK", "NOK", "DKK", "PLN", "CZK", "CAD", "AUD", "NZD",
];
pub const DEFAULT_CURRENCY: &str = "EUR";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyProblem {
    Name,
    Amount,
    Day,
    Note,
    Currency,
}

/// Trims and collapses white space, and checks a category name.
pub fn tidy_category_name(name: &mut String) -> Result<(), MoneyProblem> {
    let tidy = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if tidy.is_empty()
        || tidy.chars().count() > MAX_CATEGORY_NAME_CHARS
        || tidy.chars().any(char::is_control)
    {
        return Err(MoneyProblem::Name);
    }
    *name = tidy;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ExpenseFields {
    /// Whole cents, from 1 to [`MAX_AMOUNT_CENTS`].
    pub amount: i64,
    /// `YYYY-MM-DD`.
    pub day: String,
    /// A category of the same space, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<u64>,
    #[serde(default)]
    pub note: String,
}

impl ExpenseFields {
    /// Checks the fields and tidies the note.
    pub fn tidy(&mut self) -> Result<(), MoneyProblem> {
        if !(1..=MAX_AMOUNT_CENTS).contains(&self.amount) {
            return Err(MoneyProblem::Amount);
        }
        if !is_day(&self.day) {
            return Err(MoneyProblem::Day);
        }
        let note = self.note.trim();
        if note.chars().count() > MAX_NOTE_CHARS
            || note.chars().any(|c| c.is_control() && c != '\n')
        {
            return Err(MoneyProblem::Note);
        }
        self.note = note.to_owned();
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseCategory {
    pub id: u64,
    pub space: TaskSpace,
    /// Empty in a deleted category.
    pub name: String,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateExpenseCategory {
    pub key: Uuid,
    pub space: TaskSpace,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateExpenseCategory {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseCategoriesResponse {
    pub categories: Vec<ExpenseCategory>,
    pub head: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expense {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ExpenseFields,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateExpense {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ExpenseFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateExpense {
    #[serde(flatten)]
    pub fields: ExpenseFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpensesResponse {
    pub expenses: Vec<Expense>,
    pub head: u64,
}

/// Query of `GET /api/money/currency`: a household's, or the caller's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencyQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub household: Option<u64>,
}

impl CurrencyQuery {
    pub fn space(&self) -> TaskSpace {
        self.household
            .map_or(TaskSpace::Personal, TaskSpace::Household)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency {
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetCurrency {
    pub space: TaskSpace,
    pub currency: String,
}
