//! Boost items: one-use items for creatures, dropped by boost chests.
//!
//! The server owns what drops, what a person has and what a use does. A client
//! can ask to use an item it owns on a creature it owns, and to see what that
//! would do first; it cannot name the effect. Names and pictures belong to the
//! app, which looks items up by key, so that a newer server can add items an
//! older app shows with a plain fallback.

use serde::{Deserialize, Serialize};

use super::quest::{Creature, Rarity};

pub const BOOSTS_PATH: &str = "/api/boosts";
pub const BOOST_PREVIEW_PATH: &str = "/api/boosts/preview";
pub const BOOST_USE_PATH: &str = "/api/boosts/use";

/// The longest request id.
pub const MAX_REQUEST_ID: usize = 64;

/// A boost item the person has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoostItem {
    pub key: String,
    /// [`super::quest::BoostKind::as_str`]: `food`, `potion` or `booster`.
    pub kind: String,
    pub rarity: Rarity,
    pub season: Option<String>,
    /// How many the person has; never 0 in a list.
    pub count: u32,
    /// The experience of food and potions, or the gain of a booster.
    pub value: u32,
    /// The stat of a booster ([`super::quest::StatKey::as_str`]).
    pub stat: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoostsResponse {
    pub items: Vec<BoostItem>,
    /// The most that boosters can add to one stat of one creature.
    pub stat_bonus_cap: u32,
}

/// Uses one `item` on the creature `species`. `request_id` is chosen by the
/// client once per attempt; a request repeated with the same id uses one item
/// only and gets the same answer. A preview takes the same request and changes
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseBoostRequest {
    pub item: String,
    pub species: String,
    pub request_id: String,
}

/// Why a boost does nothing. The item is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blocked {
    /// The creature is at the level cap and cannot take experience.
    MaxLevel,
    /// The stat has reached what boosters can add to one creature.
    StatCap,
}

impl Blocked {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MaxLevel => "max_level",
            Self::StatCap => "stat_cap",
        }
    }
}

/// What using an item did, or in a preview what it would do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoostResult {
    pub item: String,
    pub species: String,
    /// An item was used up. Never true for a preview or a blocked use.
    pub used: bool,
    /// [`Blocked::as_str`] when nothing happens; the item is kept.
    pub blocked: Option<String>,
    pub experience_gained: u32,
    pub level_before: u32,
    pub level: u32,
    pub leveled_up: bool,
    /// The stat a booster raised, and by how much.
    pub stat: Option<String>,
    pub stat_gained: u32,
    /// The creature after the use (or as it would be after, in a preview),
    /// with its new level and stats. For a repeated request it is the creature
    /// as it is now.
    pub creature: Creature,
    /// How many of the item the person has left (now).
    pub count: u32,
}
