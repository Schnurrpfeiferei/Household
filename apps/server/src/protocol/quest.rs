//! Daily quests, the chests they earn and the creatures chests drop.
//!
//! The server owns all of it: which quests a person has, how far they are,
//! which chests were earned and what a chest gives. A client can only read and
//! ask for a chest to be opened. Names and pictures of quests, chests and
//! creatures belong to the app, which looks them up by key, so that a newer
//! server can add a holiday set an older app shows with a plain fallback.

use serde::{Deserialize, Serialize};

pub const QUESTS_PATH: &str = "/api/quests";
pub const CHESTS_PATH: &str = "/api/chests";
pub const CREATURES_PATH: &str = "/api/creatures";

pub fn open_chest_path(chest: u64) -> String {
    format!("{CHESTS_PATH}/{chest}/open")
}

/// How rare a creature is, from the most to the least common.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Self; 4] = [Self::Common, Self::Rare, Self::Epic, Self::Legendary];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == text)
    }
}

/// What a person has to do for a quest. The server counts these itself from
/// the changes it receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestKind {
    TaskDone,
    ShoppingAdded,
    ExpenseLogged,
    RecipeSaved,
    MealPlanned,
    NoteWritten,
    BillPaid,
    SavingDeposited,
}

impl QuestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TaskDone => "task_done",
            Self::ShoppingAdded => "shopping_added",
            Self::ExpenseLogged => "expense_logged",
            Self::RecipeSaved => "recipe_saved",
            Self::MealPlanned => "meal_planned",
            Self::NoteWritten => "note_written",
            Self::BillPaid => "bill_paid",
            Self::SavingDeposited => "saving_deposited",
        }
    }
}

/// One of today's quests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quest {
    pub id: u64,
    /// Which quest of the catalog this is; the app words it from this.
    pub key: String,
    pub kind: String,
    pub goal: u32,
    /// Never above `goal`.
    pub progress: u32,
    /// The kind of chest the quest gives.
    pub chest: String,
    /// The chest it gave, once the goal is reached.
    pub chest_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestsResponse {
    /// The UTC day the quests are for.
    pub day: String,
    pub quests: Vec<Quest>,
}

/// A chest that has not been opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest {
    pub id: u64,
    pub key: String,
    pub earned_at_ms: u64,
    /// The holiday the chest belongs to, if any.
    pub season: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChestsResponse {
    pub chests: Vec<Chest>,
}

/// A creature of the collection. `count` is 0 for one the person has not found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub species: String,
    pub rarity: Rarity,
    pub count: u32,
    pub season: Option<String>,
    pub first_at_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreaturesResponse {
    pub creatures: Vec<Creature>,
}

/// What opening a chest gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedChest {
    pub chest: u64,
    pub chest_key: String,
    pub species: String,
    pub rarity: Rarity,
    pub season: Option<String>,
    /// The first of its species the person got.
    pub is_new: bool,
    /// How many of the species the person has now.
    pub count: u32,
}
