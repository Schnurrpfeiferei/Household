//! The avatar: the 3D figure that stands for a person in the app, the free
//! colours they choose and the clothes they wear.
//!
//! The server owns what exists (the wardrobe, the free colours), what the
//! person has unlocked and what they wear. A client can set the two free
//! colours, and put on and take off clothes it has unlocked, nothing else.
//! Item ids are the ids in the 3D avatar's `manifest.json`. A colour of a piece
//! is its own item, so owning the red hoodie does not unlock the green one.
//! Skin and hair colour are free hex values, never locked. Faces are not here:
//! nobody chooses them, the app picks one for an animation or a situation.
//! The drawing belongs to the app, which looks everything up by id, so that a
//! newer server can add items an older app shows with a plain fallback.

use serde::{Deserialize, Serialize};

use super::quest::Rarity;

pub const AVATAR_PATH: &str = "/api/avatar";
pub const AVATAR_LOOK_PATH: &str = "/api/avatar/look";
pub const AVATAR_WORN_PATH: &str = "/api/avatar/worn";

/// Where on the body an item goes. A person wears at most one item per slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Hair,
    Top,
    Bottom,
    Shoes,
}

impl Slot {
    pub const ALL: [Self; 4] = [Self::Hair, Self::Top, Self::Bottom, Self::Shoes];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hair => "hair",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Shoes => "shoes",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == text)
    }

    /// Whether the slot may be empty. Only bare feet are allowed: hair, a top
    /// and a bottom are always worn.
    pub fn may_be_empty(self) -> bool {
        self == Self::Shoes
    }
}

/// The free colours: skin, hair and underwear, as hex values from [`LookOptions`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarLook {
    pub skin: String,
    pub hair_color: String,
    /// Missing from an older client's request: the server then keeps the colour the person has.
    #[serde(default)]
    pub underwear_color: String,
}

/// The colours the server accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookOptions {
    pub skin: Vec<String>,
    pub hair_color: Vec<String>,
    pub underwear_color: Vec<String>,
}

/// What a slot holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worn {
    pub slot: Slot,
    pub item: String,
}

/// An item of the wardrobe. `owned` is true for an item the person unlocked
/// and for one everyone has from the start (`default_unlocked`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WardrobeItem {
    pub key: String,
    pub slot: Slot,
    pub rarity: Rarity,
    pub season: Option<String>,
    pub default_unlocked: bool,
    pub owned: bool,
    /// When a chest unlocked it; none for a default item or a locked one.
    pub first_at_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarResponse {
    pub look: AvatarLook,
    pub options: LookOptions,
    pub worn: Vec<Worn>,
    pub items: Vec<WardrobeItem>,
}

/// Puts `item` on, in the slot it fits, or takes the slot's item off when
/// `item` is null (shoes only). The server checks that the person owns the
/// item and that it fits `slot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetWornRequest {
    pub slot: Slot,
    pub item: Option<String>,
}
