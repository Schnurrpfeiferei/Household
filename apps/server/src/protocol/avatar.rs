//! The avatar: the human figure that stands for a person in the app, the base
//! look they choose and the equipment they wear.
//!
//! The server owns what can be chosen (the options of the base look and the
//! equipment catalog), what the person owns and what they wear. A client can
//! set the base look, put on and take off equipment it owns, and nothing else.
//! The drawing belongs to the app, which looks everything up by key, so that a
//! newer server can add options an older app shows with a plain fallback.

use serde::{Deserialize, Serialize};

use super::quest::Rarity;

pub const AVATAR_PATH: &str = "/api/avatar";
pub const AVATAR_LOOK_PATH: &str = "/api/avatar/look";
pub const AVATAR_WORN_PATH: &str = "/api/avatar/worn";

/// Where on the body a piece of equipment goes. A person wears at most one
/// item per slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    /// Hats.
    Head,
    /// Glasses.
    Face,
    /// Tops.
    Outfit,
}

impl Slot {
    pub const ALL: [Self; 3] = [Self::Head, Self::Face, Self::Outfit];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Face => "face",
            Self::Outfit => "outfit",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == text)
    }
}

/// The base look: free to change at any time, no chest needed. Every value is a
/// key from [`LookOptions`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarLook {
    pub skin: String,
    pub hair_style: String,
    pub hair_color: String,
    pub face: String,
}

/// The values the server accepts for each part of the base look.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookOptions {
    pub skin: Vec<String>,
    pub hair_style: Vec<String>,
    pub hair_color: Vec<String>,
    pub face: Vec<String>,
}

/// What a slot holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worn {
    pub slot: Slot,
    pub item: String,
}

/// A piece of equipment of the collection. `count` is 0 for one the person has
/// not found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentItem {
    pub key: String,
    pub slot: Slot,
    pub rarity: Rarity,
    pub season: Option<String>,
    pub count: u32,
    pub first_at_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarResponse {
    pub look: AvatarLook,
    pub options: LookOptions,
    pub worn: Vec<Worn>,
    pub equipment: Vec<EquipmentItem>,
}

/// Puts `item` on, in the slot it fits, or takes the slot's item off when
/// `item` is null. The server checks that the person owns the item and that it
/// fits `slot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetWornRequest {
    pub slot: Slot,
    pub item: Option<String>,
}
