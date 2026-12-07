//! Expenses, typed in by hand: an amount in whole cents, a day, a category and
//! a note. Expenses and their categories are personal or belong to a
//! household, like the other lists. A space has one currency.
//!
//! The server assigns every id and a create carries a random key that only
//! makes a retry safe. A deleted expense or category stays as an empty record
//! marked `deleted`, so that a device that was offline learns of it.

use jiff::civil::Date;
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
    Receipt,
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

// --- Bills ---

pub const BILLS_PATH: &str = "/api/bills";
pub const SAVING_GOALS_PATH: &str = "/api/saving-goals";
pub const SAVING_ENTRIES_PATH: &str = "/api/saving-entries";

pub fn bill_path(bill: u64) -> String {
    format!("{BILLS_PATH}/{bill}")
}

/// Marks a bill paid: makes the expense and moves the due day, once per key.
pub fn bill_pay_path(bill: u64) -> String {
    format!("{BILLS_PATH}/{bill}/pay")
}

pub fn saving_goal_path(goal: u64) -> String {
    format!("{SAVING_GOALS_PATH}/{goal}")
}

pub fn saving_entry_path(entry: u64) -> String {
    format!("{SAVING_ENTRIES_PATH}/{entry}")
}

/// How often a bill comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repeat {
    #[default]
    Once,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

/// The day after `due` for a bill that repeats; `None` for a bill that does
/// not. `anchor` is the day of the month the bill was first due on, so a bill
/// due on the 31st moves to the end of a short month and back to the 31st.
pub fn next_due(due: &str, anchor: u32, repeat: Repeat) -> Option<String> {
    use jiff::ToSpan;
    let date: Date = due.parse().ok()?;
    let months = match repeat {
        Repeat::Once => return None,
        Repeat::Weekly => return Some(date.checked_add(7.days()).ok()?.to_string()),
        Repeat::Monthly => 1,
        Repeat::Quarterly => 3,
        Repeat::Yearly => 12,
    };
    let index = i32::from(date.year()) * 12 + i32::from(date.month()) - 1 + months;
    let (year, month) = (index.div_euclid(12), index.rem_euclid(12) + 1);
    let first = Date::new(i16::try_from(year).ok()?, i8::try_from(month).ok()?, 1).ok()?;
    let day = i8::try_from(anchor).ok()?.min(first.days_in_month());
    Some(
        Date::new(first.year(), first.month(), day)
            .ok()?
            .to_string(),
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BillFields {
    pub name: String,
    /// Whole cents, from 1 to [`MAX_AMOUNT_CENTS`].
    pub amount: i64,
    /// The next day it is due, `YYYY-MM-DD`.
    pub due: String,
    #[serde(default)]
    pub repeat: Repeat,
    /// The category its expense gets when it is paid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<u64>,
}

impl BillFields {
    pub fn tidy(&mut self) -> Result<(), MoneyProblem> {
        tidy_category_name(&mut self.name)?;
        if !(1..=MAX_AMOUNT_CENTS).contains(&self.amount) {
            return Err(MoneyProblem::Amount);
        }
        if !is_day(&self.due) {
            return Err(MoneyProblem::Day);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bill {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: BillFields,
    /// The day of the month it was first due on, which later due days keep to
    /// (the end of a short month, then back). Set by the server.
    #[serde(default)]
    pub anchor: u32,
    /// Who paid it last, and how it was shared: what the next payment starts from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payer: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_split: Option<Split>,
    /// Removed, or a bill that does not repeat and was paid.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateBill {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: BillFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateBill {
    #[serde(flatten)]
    pub fields: BillFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillsResponse {
    pub bills: Vec<Bill>,
    pub head: u64,
}

/// Pays a bill. The key makes a retry safe: the expense is the one with this
/// key, so using it again makes no second expense and moves nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayBill {
    pub key: Uuid,
    /// The day it was paid, which is the day of the expense.
    pub day: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<Split>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paid {
    pub bill: Bill,
    pub expense: Expense,
}

// --- Savings goals ---

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavingGoalFields {
    pub name: String,
    /// Whole cents to save, from 1 to [`MAX_AMOUNT_CENTS`].
    pub target: i64,
    /// A day to reach it by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

impl SavingGoalFields {
    pub fn tidy(&mut self) -> Result<(), MoneyProblem> {
        tidy_category_name(&mut self.name)?;
        if !(1..=MAX_AMOUNT_CENTS).contains(&self.target) {
            return Err(MoneyProblem::Amount);
        }
        if self.date.as_deref().is_some_and(|d| !is_day(d)) {
            return Err(MoneyProblem::Day);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavingGoal {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: SavingGoalFields,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateSavingGoal {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: SavingGoalFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateSavingGoal {
    #[serde(flatten)]
    pub fields: SavingGoalFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavingGoalsResponse {
    pub goals: Vec<SavingGoal>,
    pub head: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavingEntryFields {
    pub goal: u64,
    /// Whole cents: positive for a deposit, negative for a withdrawal.
    pub amount: i64,
    pub day: String,
    #[serde(default)]
    pub note: String,
}

impl SavingEntryFields {
    pub fn tidy(&mut self) -> Result<(), MoneyProblem> {
        if self.amount == 0 || self.amount.abs() > MAX_AMOUNT_CENTS {
            return Err(MoneyProblem::Amount);
        }
        if !is_day(&self.day) {
            return Err(MoneyProblem::Day);
        }
        let note = self.note.trim();
        if note.chars().count() > MAX_NOTE_CHARS || note.chars().any(char::is_control) {
            return Err(MoneyProblem::Note);
        }
        self.note = note.to_owned();
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavingEntry {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: SavingEntryFields,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateSavingEntry {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: SavingEntryFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavingEntriesResponse {
    pub entries: Vec<SavingEntry>,
    pub head: u64,
}

// --- Receipts ---

pub const RECEIPTS_PATH: &str = "/api/receipts";

pub fn receipt_path(receipt: u64) -> String {
    format!("{RECEIPTS_PATH}/{receipt}")
}

pub const MAX_RECEIPT_ITEMS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptItem {
    pub name: String,
    /// Whole cents; negative for a discount.
    pub amount: i64,
    /// A category of the same space, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<u64>,
}

/// Where a receipt that an AI reads from its photo is (#35). A receipt that a
/// person typed or confirmed has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptRead {
    /// The job is reading the photo; the fields are empty.
    Reading,
    /// The AI filled in what it could read; nobody has checked it yet.
    Check,
    /// No AI could read it (none set up, or it failed); it is typed in.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReceiptFields {
    pub shop: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    /// What was paid, in whole cents.
    pub total: i64,
    #[serde(default)]
    pub items: Vec<ReceiptItem>,
    /// A document of the same space: the photo of the receipt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<u64>,
    /// The expenses were made. Only a receipt whose items add up to its total
    /// (or that has no items) can be converted, and a converted receipt no
    /// longer changes.
    #[serde(default)]
    pub converted: bool,
    /// Only the server sets this. Saving a receipt, in any way, clears it: that
    /// is the person checking it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<ReceiptRead>,
}

/// The photo of a receipt, which an AI is to read (#35).
pub const RECEIPT_READS_PATH: &str = "/api/receipts/read";

/// Reasonable limits for what an AI read, in whole cents: a receipt of more than
/// this is more likely a misreading than a purchase.
pub const MAX_READ_CENTS: i64 = 10_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateReceiptRead {
    /// Makes a retry safe: the same key gives the same receipt, read once.
    pub key: Uuid,
    pub space: TaskSpace,
    /// A document of the same space: the photo (JPEG, PNG, WebP or GIF).
    pub photo: u64,
    /// The language of the receipt's text, such as `de`, when it is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl ReceiptFields {
    pub fn item_sum(&self) -> i64 {
        self.items.iter().map(|i| i.amount).sum()
    }

    pub fn tidy(&mut self) -> Result<(), MoneyProblem> {
        tidy_category_name(&mut self.shop)?;
        if !(1..=MAX_AMOUNT_CENTS).contains(&self.total) {
            return Err(MoneyProblem::Amount);
        }
        if !is_day(&self.day) {
            return Err(MoneyProblem::Day);
        }
        if self.items.len() > MAX_RECEIPT_ITEMS {
            return Err(MoneyProblem::Receipt);
        }
        for item in &mut self.items {
            let name = item.name.split_whitespace().collect::<Vec<_>>().join(" ");
            if name.is_empty()
                || name.chars().count() > MAX_CATEGORY_NAME_CHARS
                || name.chars().any(char::is_control)
            {
                return Err(MoneyProblem::Name);
            }
            item.name = name;
            if item.amount == 0 || item.amount.abs() > MAX_AMOUNT_CENTS {
                return Err(MoneyProblem::Amount);
            }
        }
        if self.converted && !self.items.is_empty() && self.item_sum() != self.total {
            return Err(MoneyProblem::Receipt);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ReceiptFields,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateReceipt {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ReceiptFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateReceipt {
    #[serde(flatten)]
    pub fields: ReceiptFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptsResponse {
    pub receipts: Vec<Receipt>,
    pub head: u64,
}
