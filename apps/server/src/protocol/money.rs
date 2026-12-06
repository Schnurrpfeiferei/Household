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
pub const BUDGETS_PATH: &str = "/api/budgets";

pub fn budget_path(budget: u64) -> String {
    format!("{BUDGETS_PATH}/{budget}")
}

pub fn expense_category_path(category: u64) -> String {
    format!("{EXPENSE_CATEGORIES_PATH}/{category}")
}

pub fn expense_path(expense: u64) -> String {
    format!("{EXPENSES_PATH}/{expense}")
}

pub const MAX_CATEGORY_NAME_CHARS: usize = 100;
pub const MAX_NOTE_CHARS: usize = 500;
/// Percentages are in hundredths of a percent, so 100 % is this.
pub const FULL_BASIS_POINTS: u32 = 10_000;
/// Most people in one split.
pub const MAX_SPLIT_PEOPLE: usize = 50;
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
    Split,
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

/// One person's part of an expense, in hundredths of a percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Share {
    pub user: u64,
    pub bp: u32,
}

/// How a household expense is shared among the members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Split {
    /// Among all members of the household, the payer included.
    Equal,
    /// Not shared: the payer carries all of it.
    Alone,
    /// For the others: among all members except the payer.
    Others,
    /// By percentages that add up to 100: at least one person, each once.
    Percent { shares: Vec<Share> },
}

impl Split {
    /// Whether a split is well formed; the people are checked against the household by the store.
    pub fn check(&self) -> Result<(), MoneyProblem> {
        let Split::Percent { shares } = self else {
            return Ok(());
        };
        let mut seen = std::collections::HashSet::new();
        let total: u64 = shares.iter().map(|s| u64::from(s.bp)).sum();
        if shares.is_empty()
            || shares.len() > MAX_SPLIT_PEOPLE
            || shares.iter().any(|s| s.bp == 0 || !seen.insert(s.user))
            || total != u64::from(FULL_BASIS_POINTS)
        {
            return Err(MoneyProblem::Split);
        }
        Ok(())
    }

    /// The people a split names, besides the payer.
    pub fn named(&self) -> Vec<u64> {
        match self {
            Split::Percent { shares } => shares.iter().map(|s| s.user).collect(),
            _ => Vec::new(),
        }
    }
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
    /// The household member who paid; only in a household. A household
    /// expense with a split and no payer was paid by whoever made it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<u64>,
    /// How it is shared; none means not shared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<Split>,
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
        if let Some(split) = &self.split {
            split.check()?;
        }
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

/// A monthly limit: for all expenses of a space, or for one category.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BudgetFields {
    /// A category of the same space; none for the budget of everything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<u64>,
    /// Whole cents a month, from 1 to [`MAX_AMOUNT_CENTS`].
    pub amount: i64,
}

impl BudgetFields {
    pub fn tidy(&self) -> Result<(), MoneyProblem> {
        if (1..=MAX_AMOUNT_CENTS).contains(&self.amount) {
            Ok(())
        } else {
            Err(MoneyProblem::Amount)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: BudgetFields,
    /// Removed, or its category was deleted. The amount is then 0.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

/// Creating a budget for a category that already has one changes that one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateBudget {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: BudgetFields,
}

/// Only the amount of a budget changes; its category stays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateBudget {
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetsResponse {
    pub budgets: Vec<Budget>,
    pub head: u64,
}
