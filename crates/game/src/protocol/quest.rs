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
pub const COMPANION_PATH: &str = "/api/companion";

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

/// What a chest drops. A chest drops one kind only: creatures, a piece of
/// clothing for the 3D avatar or boost items. A newer server may add kinds; an older app shows a
/// plain chest it cannot open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DropKind {
    Creature,
    /// One clothing item the person does not own yet.
    Clothing,
    /// One-use items for creatures.
    Boost,
}

impl DropKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Creature => "creature",
            Self::Clothing => "clothing",
            Self::Boost => "boost",
        }
    }
}

/// The element of a species. Every species has exactly one. The set is meant
/// for a chart of strengths and weaknesses in battles later; nothing uses it
/// for that yet, and a newer server may add more, which an older app shows
/// with a plain icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Fire,
    Water,
    Plant,
}

impl Element {
    pub const ALL: [Self; 3] = [Self::Fire, Self::Water, Self::Plant];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Water => "water",
            Self::Plant => "plant",
        }
    }
}

/// What a creature is worth in a fight, at one level. Computed by the server
/// from the species, the level and the permanent gains of stat boosters, so it
/// is the same on every device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub health: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
}

impl Stats {
    pub fn total(self) -> u32 {
        self.health + self.attack + self.defense + self.speed
    }

    pub fn get(self, stat: StatKey) -> u32 {
        match stat {
            StatKey::Health => self.health,
            StatKey::Attack => self.attack,
            StatKey::Defense => self.defense,
            StatKey::Speed => self.speed,
        }
    }

    pub fn with(mut self, stat: StatKey, value: u32) -> Self {
        match stat {
            StatKey::Health => self.health = value,
            StatKey::Attack => self.attack = value,
            StatKey::Defense => self.defense = value,
            StatKey::Speed => self.speed = value,
        }
        self
    }

    pub fn plus(self, other: Self) -> Self {
        Self {
            health: self.health + other.health,
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            speed: self.speed + other.speed,
        }
    }
}

/// One of the four stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatKey {
    Health,
    Attack,
    Defense,
    Speed,
}

impl StatKey {
    pub const ALL: [Self; 4] = [Self::Health, Self::Attack, Self::Defense, Self::Speed];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Health => "health",
            Self::Attack => "attack",
            Self::Defense => "defense",
            Self::Speed => "speed",
        }
    }
}

/// What a boost item does to a creature: food and experience potions give
/// experience, a stat booster adds to one stat for good, up to a cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostKind {
    Food,
    Potion,
    Booster,
}

impl BoostKind {
    pub const ALL: [Self; 3] = [Self::Food, Self::Potion, Self::Booster];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Potion => "potion",
            Self::Booster => "booster",
        }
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
    /// Cook mode finished for a recipe.
    MealCooked,
    /// A shopping item ticked into the basket.
    ShoppingTicked,
    /// A recurring task (a routine) checked for a day.
    RoutineDone,
    /// Anything that counts for another kind counts for this one, each thing
    /// once a day. Never recorded itself.
    AnyActivity,
    /// Every daily quest of a day done. Counts for weekly quests only, once a
    /// day.
    DailiesCleared,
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
            Self::MealCooked => "meal_cooked",
            Self::ShoppingTicked => "shopping_ticked",
            Self::RoutineDone => "routine_done",
            Self::AnyActivity => "any_activity",
            Self::DailiesCleared => "dailies_cleared",
        }
    }

    pub const ALL: [Self; 13] = [
        Self::TaskDone,
        Self::ShoppingAdded,
        Self::ExpenseLogged,
        Self::RecipeSaved,
        Self::MealPlanned,
        Self::NoteWritten,
        Self::BillPaid,
        Self::SavingDeposited,
        Self::MealCooked,
        Self::ShoppingTicked,
        Self::RoutineDone,
        Self::AnyActivity,
        Self::DailiesCleared,
    ];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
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
    /// This week's quests: harder, with bigger chests. Weeks run Monday to
    /// Sunday, UTC. Empty from a server older than weekly quests.
    #[serde(default)]
    pub weekly: Vec<Quest>,
    /// The last day (Sunday) of the week of `weekly`, as `YYYY-MM-DD`.
    #[serde(default)]
    pub week_ends: String,
}

/// A chest that has not been opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest {
    pub id: u64,
    pub key: String,
    pub earned_at_ms: u64,
    /// The holiday the chest belongs to, if any.
    pub season: Option<String>,
    /// What it drops ([`DropKind::as_str`]): `creature`, `clothing` or `boost`.
    pub drops: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChestsResponse {
    pub chests: Vec<Chest>,
}

/// A creature of the collection. `count` is 0 for one the person has not found;
/// its level is 1 then, and its stats are those of level 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub species: String,
    pub rarity: Rarity,
    /// The element of the species ([`Element::as_str`]); `unknown` for one
    /// the catalog no longer has.
    pub element: String,
    pub count: u32,
    pub season: Option<String>,
    pub first_at_ms: Option<u64>,
    pub level: u32,
    /// Experience towards the next level.
    pub experience: u32,
    /// The experience the next level asks for; none at the level cap.
    pub next_level_experience: Option<u32>,
    /// The stats now, with the permanent gains of stat boosters in them.
    pub stats: Stats,
    /// The permanent gains of stat boosters, which are in `stats` already.
    pub bonus: Stats,
    /// The person's companion, which gets the experience of daily play.
    pub companion: bool,
}

/// Picks the companion. The server checks that the person owns the species.
/// `species: null` picks none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetCompanionRequest {
    pub species: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreaturesResponse {
    pub creatures: Vec<Creature>,
}

/// What opening a chest gave: a creature, a piece of avatar clothing or a
/// boost item, by `kind`. For clothing, `species` is empty, `item` and `slot` say what
/// dropped, `rarity`, `season`, `is_new` and `count` are those of the item, and
/// the creature-only fields are neutral (`element` empty, no experience,
/// level 1). A boost chest is the same: `item` is the boost item, `slot` is
/// none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedChest {
    pub chest: u64,
    pub chest_key: String,
    /// [`DropKind::as_str`].
    pub kind: String,
    pub species: String,
    pub rarity: Rarity,
    /// The element of the species ([`Element::as_str`]).
    pub element: String,
    pub season: Option<String>,
    /// The first of its kind the person got.
    pub is_new: bool,
    /// How many of the kind the person has now.
    pub count: u32,
    /// Experience a duplicate gave to its species; 0 for a new one, or at the
    /// level cap.
    pub experience_gained: u32,
    /// The level of the species after this chest.
    pub level: u32,
    /// Whether this chest raised the level.
    pub leveled_up: bool,
    /// The experience of the species towards its next level now, and what the
    /// next level asks for (none at the cap), to show how far a duplicate got it.
    pub experience: u32,
    pub next_level_experience: Option<u32>,
    /// The clothing or boost item that dropped, for those chests.
    pub item: Option<String>,
    /// The slot of that clothing ([`crate::protocol::avatar::Slot::as_str`]).
    pub slot: Option<String>,
}
