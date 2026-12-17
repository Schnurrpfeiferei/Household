//! Creature battles: what a fighter, an action and a turn look like on the wire.
//!
//! A battle has two sides of up to [`TEAM_SIZE`] creatures. Each turn both
//! sides pick one [`Action`] at the same time and the server resolves the turn
//! into [`BattleEvent`]s. The rules live in `crate::battle`; the client only
//! picks actions and plays the events back. Side 0 is always the person who
//! asks, so a duel between two people later reads the same from both ends.

use serde::{Deserialize, Serialize};

use super::quest::Element;

/// The most creatures one side brings.
pub const TEAM_SIZE: usize = 3;
/// Focus a heart move needs, and the most a creature holds.
pub const FOCUS_MAX: u32 = 3;
/// Turns a creature waits after an element burst before the next one.
pub const BURST_COOLDOWN: u32 = 2;
/// After this many turns a battle ends in a draw.
pub const TURN_LIMIT: u32 = 60;

/// What a side does in a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// A plain hit. Gives 1 focus.
    Strike,
    /// A stronger hit of the creature's element, then [`BURST_COOLDOWN`] turns of rest.
    Burst,
    /// Halves the damage taken this turn and gives 2 focus. A second brace
    /// right after the first does nothing.
    Brace,
    /// The strongest hit. Needs [`FOCUS_MAX`] focus, uses it all and goes
    /// through a brace.
    Heart,
    /// Puts another creature of the team in front, before anyone hits.
    Swap { to: u32 },
}

/// One creature in a battle, with its numbers as they are now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fighter {
    pub species: String,
    pub element: Element,
    pub level: u32,
    /// The guardian of a dungeon's last floor: more health.
    pub boss: bool,
    pub health: u32,
    pub max_health: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
    pub focus: u32,
    /// Turns until the next element burst; 0 when it is ready.
    pub cooldown: u32,
    /// It braced in the last turn, so a brace now would do nothing.
    pub braced_last: bool,
}

impl Fighter {
    pub fn fainted(&self) -> bool {
        self.health == 0
    }
}

/// One side of a battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleSide {
    /// The index of the creature in front.
    pub active: u32,
    pub fighters: Vec<Fighter>,
}

/// What happened in a turn, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Strike,
    Burst,
    Brace,
    Heart,
    Swap,
    /// A creature has no health left.
    Faint,
    /// The next creature of a side comes to the front after one fainted.
    SendIn,
}

/// How well a hit's element fared against the creature it hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Strong,
    Weak,
}

/// One thing that happened in a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleEvent {
    pub kind: EventKind,
    /// The side it happened to (or that acted): 0 or 1.
    pub side: u32,
    /// The creature of that side, by index.
    pub fighter: u32,
    /// For a hit: the creature of the other side it hit, by index.
    pub target: Option<u32>,
    /// For a hit: the damage done.
    pub damage: u32,
    /// For a hit: whether the element made it stronger or weaker.
    pub effect: Option<Effect>,
    /// For a hit: the target braced and took half. For a brace: it worked.
    pub braced: bool,
    /// For a hit: the target's health afterwards.
    pub health_after: u32,
}

/// How a battle ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Side 0 won.
    Won,
    /// Side 1 won.
    Lost,
    /// The turn limit was reached.
    Draw,
    /// Side 0 left the battle.
    Fled,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Draw => "draw",
            Self::Fled => "fled",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Won, Self::Lost, Self::Draw, Self::Fled]
            .into_iter()
            .find(|o| o.as_str() == text)
    }
}

pub const DUNGEONS_PATH: &str = "/api/dungeons";
pub const BATTLES_PATH: &str = "/api/battles";

pub fn battle_path(battle: u64) -> String {
    format!("{BATTLES_PATH}/{battle}")
}

pub fn battle_turn_path(battle: u64) -> String {
    format!("{BATTLES_PATH}/{battle}/turn")
}

pub fn battle_flee_path(battle: u64) -> String {
    format!("{BATTLES_PATH}/{battle}/flee")
}

/// What kind of battle it is. Only dungeons for now; duels between people come later.
pub const KIND_DUNGEON: &str = "dungeon";

/// Why a dungeon cannot be entered yet.
pub const LOCKED_PREVIOUS: &str = "previous";
pub const LOCKED_LEVEL: &str = "level";

/// A creature a floor sends against the team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foe {
    pub species: String,
    pub element: Element,
    pub level: u32,
    pub boss: bool,
}

/// One floor of a dungeon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Floor {
    /// From 1.
    pub number: u32,
    pub foes: Vec<Foe>,
    /// The chest the first clear gives ([`super::quest::Chest::key`]).
    pub reward: String,
    pub cleared: bool,
}

/// A dungeon of the world. Names and pictures belong to the app, by key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dungeon {
    pub key: String,
    /// The element of most of its foes; none for a mixed one.
    pub element: Option<Element>,
    /// Every creature on the team must be at least this level.
    pub min_level: u32,
    pub floors: Vec<Floor>,
    /// How many floors the person has cleared; they are cleared in order.
    pub cleared: u32,
    /// Why it cannot be entered: [`LOCKED_PREVIOUS`] while the boss of the
    /// dungeon before is not beaten, [`LOCKED_LEVEL`] while no creature of the
    /// person is at `min_level`. None when it can.
    pub locked: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DungeonsResponse {
    pub dungeons: Vec<Dungeon>,
    pub team_size: u32,
    /// The battle the person has not finished, if any.
    pub battle: Option<u64>,
}

/// Starts a battle on a floor of a dungeon with up to [`TEAM_SIZE`] creatures
/// the person owns, each at least the dungeon's level. The floor must be one
/// already cleared or the next one. An unfinished battle counts as fled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartBattle {
    pub dungeon: String,
    pub floor: u32,
    pub team: Vec<String>,
}

/// The action of the person for turn `turn` ([`Battle::turn`]). A request
/// repeated for a turn that was just played gets the same answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnRequest {
    pub turn: u32,
    pub action: Action,
}

/// What a won battle gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleReward {
    pub chest: u64,
    pub key: String,
}

/// A battle as the person sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battle {
    pub id: u64,
    /// [`KIND_DUNGEON`].
    pub kind: String,
    pub dungeon: String,
    pub floor: u32,
    /// The number of the next turn, from 0.
    pub turn: u32,
    pub you: BattleSide,
    pub foe: BattleSide,
    pub outcome: Option<Outcome>,
    /// What happened in the last turn, in order.
    pub events: Vec<BattleEvent>,
    /// The chest of a first clear, once won.
    pub reward: Option<BattleReward>,
}
