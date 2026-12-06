//! The home inventory: what a household owns and where it is. An item is
//! personal (only its owner sees it) or belongs to a household (every member
//! sees and changes it). Something the caller may not see is answered like
//! something that does not exist.
//!
//! Like contacts, the server assigns every id and a create carries a random
//! [`CreateItem::key`] that only makes a retry safe. A deleted item stays on the
//! server as an empty record marked [`Item::deleted`], so that a device that was
//! offline learns of the deletion; its text is gone.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::task::TaskSpace;

/// Lists the items changed since a version, and creates one.
pub const ITEMS_PATH: &str = "/api/items";

/// Longest name or place, in Unicode scalar values.
pub const MAX_ITEM_FIELD_CHARS: usize = 200;

/// Longest note, in Unicode scalar values.
pub const MAX_ITEM_NOTE_CHARS: usize = 2000;

/// Largest quantity of one item.
pub const MAX_ITEM_QUANTITY: u32 = 1_000_000;

/// Path of one item, to change or delete it.
pub fn item_path(item: u64) -> String {
    format!("{ITEMS_PATH}/{item}")
}

/// Path of the item list from a version on, including the query string.
pub fn items_since_path(since: u64) -> String {
    format!("{ITEMS_PATH}?since={since}")
}

/// What a person can write about an item. Empty text is no value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemFields {
    /// From 1 to [`MAX_ITEM_FIELD_CHARS`] characters.
    pub name: String,
    /// Where it is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// From 1 to [`MAX_ITEM_QUANTITY`]. Zero only in a deleted item.
    pub quantity: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Why an item is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemProblem {
    Name,
    /// A place or note that is too long.
    TooLong,
    Quantity,
}

fn tidy(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

impl ItemFields {
    /// Trims every field, turns white space into no value, and checks the
    /// result. Both the client and the server run this, so they agree.
    pub fn tidy(&mut self) -> Result<(), ItemProblem> {
        self.name = self.name.trim().to_owned();
        tidy(&mut self.place);
        tidy(&mut self.note);
        let line_ok = |text: &str| {
            text.chars().count() <= MAX_ITEM_FIELD_CHARS && !text.chars().any(char::is_control)
        };
        if self.name.is_empty() || !line_ok(&self.name) {
            return Err(ItemProblem::Name);
        }
        if self.place.as_deref().is_some_and(|place| !line_ok(place)) {
            return Err(ItemProblem::TooLong);
        }
        if self
            .note
            .as_deref()
            .is_some_and(|note| note.chars().count() > MAX_ITEM_NOTE_CHARS)
        {
            return Err(ItemProblem::TooLong);
        }
        if !(1..=MAX_ITEM_QUANTITY).contains(&self.quantity) {
            return Err(ItemProblem::Quantity);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Assigned by the server.
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ItemFields,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    /// Position of the latest change to this item in the server's order of
    /// changes. A higher version replaces a lower one: the last change to reach
    /// the server wins.
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateItem {
    /// Makes sending this request again safe.
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ItemFields,
}

/// Replaces every field of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateItem {
    #[serde(flatten)]
    pub fields: ItemFields,
}

/// What a client asking for changes gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemsResponse {
    /// Every visible item, deleted ones included, whose version is above
    /// `since`, lowest version first.
    pub items: Vec<Item>,
    /// The highest version the server has assigned at the time of the answer.
    pub head: u64,
}

/// Query parameters of an item list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemsQuery {
    /// Only items with a higher version. Zero, or absent, asks for all.
    #[serde(default)]
    pub since: u64,
}

/// Whether every word of `query` is found in the name, place or note of
/// `fields`. Words are separated by white space; letters ignore case. An empty
/// query matches everything.
pub fn matches(fields: &ItemFields, query: &str) -> bool {
    let haystack = [
        Some(fields.name.as_str()),
        fields.place.as_deref(),
        fields.note.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n")
    .to_lowercase();
    query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}
