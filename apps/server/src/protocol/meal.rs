//! The meal planner: named plans per space, and the recipes in their slots.
//! Plans and meals are personal or belong to a household, like the other
//! lists. A plan only holds recipes of its own space.
//!
//! The server assigns every id and a create carries a random key that only
//! makes a retry safe. A deleted plan or meal stays as an empty record marked
//! `deleted`, so that a device that was offline learns of it.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::task::TaskSpace;

pub const MEAL_PLANS_PATH: &str = "/api/meal-plans";
pub const MEALS_PATH: &str = "/api/meals";

/// The slots of a day, in order. There is no snack slot.
pub const SLOTS: &[&str] = &["breakfast", "midday", "afternoon"];

pub const MAX_PLAN_NAME_CHARS: usize = 200;
pub const MAX_MEAL_SERVINGS: u32 = 1000;
/// Longest day range that can go on a shopping list.
pub const MAX_RANGE_DAYS: i64 = 366;

pub fn meal_plan_path(plan: u64) -> String {
    format!("{MEAL_PLANS_PATH}/{plan}")
}

pub fn meal_path(meal: u64) -> String {
    format!("{MEALS_PATH}/{meal}")
}

/// Puts the recipes planned in a day range on a shopping list.
pub fn meal_plan_shopping_path(plan: u64) -> String {
    format!("{MEAL_PLANS_PATH}/{plan}/shopping")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MealProblem {
    Name,
    Day,
    Slot,
    Servings,
    Range,
}

/// The place of a slot in a day, for comparing two meals.
pub fn slot_index(slot: &str) -> Option<usize> {
    SLOTS.iter().position(|s| *s == slot)
}

/// Whether the meal at (`day`, `slot`) comes strictly after the one at
/// (`first_day`, `first_slot`).
pub fn is_after(day: &str, slot: &str, first_day: &str, first_slot: &str) -> bool {
    (day, slot_index(slot)) > (first_day, slot_index(first_slot))
}

/// Whether `day` is a plain `YYYY-MM-DD` that exists.
pub fn is_day(day: &str) -> bool {
    // `Date` also reads forms like `+2026-01-02`; only the plain one is a day here.
    day.len() == 10
        && day.bytes().filter(|b| *b == b'-').count() == 2
        && day.parse::<Date>().is_ok()
}

/// Trims a plan's name and checks it.
pub fn tidy_plan_name(name: &mut String) -> Result<(), MealProblem> {
    *name = name.trim().to_owned();
    if name.is_empty()
        || name.chars().count() > MAX_PLAN_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(MealProblem::Name);
    }
    Ok(())
}

/// Checks a range of days: both exist, `from` is not after `to`, and it is at
/// most [`MAX_RANGE_DAYS`] long.
pub fn check_range(from: &str, to: &str) -> Result<(), MealProblem> {
    if !is_day(from) || !is_day(to) {
        return Err(MealProblem::Day);
    }
    let (a, b): (Date, Date) = (from.parse().unwrap(), to.parse().unwrap());
    let days = i64::from((b - a).get_days());
    if !(0..MAX_RANGE_DAYS).contains(&days) {
        return Err(MealProblem::Range);
    }
    Ok(())
}

/// What a person can write about a meal: a recipe in a slot of a day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealFields {
    pub plan: u64,
    /// `YYYY-MM-DD`.
    pub day: String,
    /// One of [`SLOTS`].
    pub slot: String,
    pub recipe: u64,
    /// From 1 to [`MAX_MEAL_SERVINGS`]; the shopping list is scaled to it.
    pub servings: u32,
    /// Set on a leftover: the meal in the same plan that cooked the batch, with
    /// the same recipe and an earlier slot. The shopping list buys the whole
    /// batch (the cooking meal's servings and those of every leftover) on the
    /// cooking meal and nothing for a leftover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leftover_of: Option<u64>,
}

impl MealFields {
    pub fn tidy(&self) -> Result<(), MealProblem> {
        if !is_day(&self.day) {
            return Err(MealProblem::Day);
        }
        if !SLOTS.contains(&self.slot.as_str()) {
            return Err(MealProblem::Slot);
        }
        if !(1..=MAX_MEAL_SERVINGS).contains(&self.servings) {
            return Err(MealProblem::Servings);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealPlan {
    pub id: u64,
    pub space: TaskSpace,
    /// Empty in a deleted plan.
    pub name: String,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateMealPlan {
    pub key: Uuid,
    pub space: TaskSpace,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMealPlan {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealPlansResponse {
    pub plans: Vec<MealPlan>,
    pub head: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meal {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: MealFields,
    /// Removed, or its recipe was deleted. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateMeal {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: MealFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMeal {
    #[serde(flatten)]
    pub fields: MealFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealsResponse {
    pub meals: Vec<Meal>,
    pub head: u64,
}

/// Adds the recipes planned from `from` to `to` (both included) to a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddPlanToList {
    pub list: u64,
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}
