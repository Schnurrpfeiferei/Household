//! Shopping lists: several per space, each with items that can be ticked into
//! "the basket". Lists and items are personal (only their owner sees them) or
//! belong to a household (every member sees and changes them). Something the
//! caller may not see is answered like something that does not exist.
//!
//! The server assigns every id and a create carries a random key that only
//! makes a retry safe. A deleted list or item stays as an empty record marked
//! `deleted`, so that a device that was offline learns of it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::recipe::UNITS;
use crate::protocol::task::TaskSpace;

/// Lists the shopping lists changed since a version, and creates one.
pub const SHOPPING_LISTS_PATH: &str = "/api/shopping-lists";

/// Lists the items changed since a version, and creates one.
pub const SHOPPING_ITEMS_PATH: &str = "/api/shopping-items";

/// Longest list name or item name, in Unicode scalar values.
pub const MAX_SHOPPING_NAME_CHARS: usize = 200;

/// Longest shop identifier.
pub const MAX_SHOP_CHARS: usize = 40;

/// Largest amount of an item.
pub const MAX_SHOPPING_AMOUNT: f64 = 1_000_000.0;

pub fn shopping_list_path(list: u64) -> String {
    format!("{SHOPPING_LISTS_PATH}/{list}")
}

pub fn shopping_item_path(item: u64) -> String {
    format!("{SHOPPING_ITEMS_PATH}/{item}")
}

/// Puts a recipe's ingredients on a list.
pub fn shopping_recipe_path(list: u64) -> String {
    format!("{SHOPPING_LISTS_PATH}/{list}/recipe")
}

/// Why a list or an item is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShoppingProblem {
    /// A missing or too long name.
    Name,
    /// An amount that is not a number above 0 and at most [`MAX_SHOPPING_AMOUNT`].
    Amount,
    /// A unit that is not in the list, or a unit without an amount.
    Unit,
    /// A shop that is not a short identifier of lower case letters, digits and dashes.
    Shop,
}

fn line_ok(text: &str) -> bool {
    text.chars().count() <= MAX_SHOPPING_NAME_CHARS && !text.chars().any(char::is_control)
}

/// Trims a list's name and checks it.
pub fn tidy_list_name(name: &mut String) -> Result<(), ShoppingProblem> {
    *name = name.trim().to_owned();
    if name.is_empty() || !line_ok(name) {
        return Err(ShoppingProblem::Name);
    }
    Ok(())
}

/// Rounds to four decimals, so that sums of amounts do not collect noise.
pub fn round_amount(amount: f64) -> f64 {
    (amount * 10_000.0).round() / 10_000.0
}

/// What a person can write about an item.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemFields {
    /// The list the item is on.
    pub list: u64,
    /// From 1 to [`MAX_SHOPPING_NAME_CHARS`] characters.
    pub name: String,
    /// Absent when unknown: nothing is guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// One of the recipe units; only with an amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// In the basket.
    #[serde(default)]
    pub ticked: bool,
    /// The shop (supermarket chain) the item was moved to, as the app names
    /// it; absent on the default list. A line moved to a shop is never merged
    /// into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<String>,
}

impl ItemFields {
    /// Trims and checks the fields. Both the client and the server run this.
    pub fn tidy(&mut self) -> Result<(), ShoppingProblem> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() || !line_ok(&self.name) {
            return Err(ShoppingProblem::Name);
        }
        self.unit = self
            .unit
            .take()
            .map(|u| u.trim().to_owned())
            .filter(|u| !u.is_empty());
        if let Some(amount) = self.amount {
            if !amount.is_finite() || amount <= 0.0 || amount > MAX_SHOPPING_AMOUNT {
                return Err(ShoppingProblem::Amount);
            }
            self.amount = Some(round_amount(amount));
            if self.amount == Some(0.0) {
                return Err(ShoppingProblem::Amount);
            }
        }
        self.shop = self
            .shop
            .take()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        if self.shop.as_deref().is_some_and(|s| {
            s.len() > MAX_SHOP_CHARS
                || !s
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        }) {
            return Err(ShoppingProblem::Shop);
        }
        if let Some(unit) = self.unit.as_deref()
            && (self.amount.is_none() || !UNITS.contains(&unit))
        {
            return Err(ShoppingProblem::Unit);
        }
        Ok(())
    }

    /// The name with case and white space ignored, which is how lines are compared.
    pub fn merge_name(&self) -> String {
        self.name
            .chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect()
    }

    /// Whether `other` is added to this line instead of becoming a line of its
    /// own: same name (ignoring case and spaces), same unit, neither ticked,
    /// and both or neither with an amount.
    pub fn merges_with(&self, other: &Self) -> bool {
        self.list == other.list
            && self.shop.is_none()
            && other.shop.is_none()
            && !self.ticked
            && !other.ticked
            && self.merge_name() == other.merge_name()
            && self.unit == other.unit
            && self.amount.is_some() == other.amount.is_some()
    }

    /// Adds the amount of `other` to this line.
    pub fn absorb(&mut self, other: &Self) {
        if let (Some(a), Some(b)) = (self.amount, other.amount) {
            self.amount = Some(round_amount(a + b));
        }
    }
}

/// A shopping list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShoppingList {
    pub id: u64,
    pub space: TaskSpace,
    /// Empty in a deleted list.
    pub name: String,
    /// The caller made the list, or owns its household: only they may delete it.
    #[serde(default)]
    pub can_delete: bool,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateShoppingList {
    /// Makes sending this request again safe.
    pub key: Uuid,
    pub space: TaskSpace,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateShoppingList {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShoppingListsResponse {
    pub lists: Vec<ShoppingList>,
    pub head: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingItem {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ItemFields,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateShoppingItem {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ItemFields,
}

/// Replaces every field of an item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateShoppingItem {
    #[serde(flatten)]
    pub fields: ItemFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingItemsResponse {
    pub items: Vec<ShoppingItem>,
    pub head: u64,
}

/// Adds the ingredients of a recipe to a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddRecipe {
    pub recipe: u64,
    /// Scales the amounts from the recipe's servings. Absent: as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servings: Option<u32>,
    /// The language of the default staples, when the list's space has no
    /// pantry yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// How many lines were made and how many added to a line that was there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddRecipeResponse {
    pub added: u32,
    pub merged: u32,
    /// The names of ingredients left out because the space's pantry has them.
    #[serde(default)]
    pub skipped: Vec<String>,
}
