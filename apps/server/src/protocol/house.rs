//! Houses (#257): every person has a room they decorate. The server owns the
//! furniture catalog, what each person owns and their layout; crafting takes
//! items from the world's pocket. Household members can visit each other's
//! houses and look around.

use serde::{Deserialize, Serialize};

use super::world::{PocketItem, PocketResponse};

pub const HOUSE_PATH: &str = "/api/house";
pub const HOUSE_CRAFT_PATH: &str = "/api/house/craft";
/// `GET /api/houses/{user}`: the house of someone who shares a household.
pub const HOUSES_PATH: &str = "/api/houses";

/// A placed piece: its top-left tile and a quarter turn (0 to 3; an odd turn swaps width and depth).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed {
    pub piece: String,
    pub x: u32,
    pub z: u32,
    pub turn: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseLayout {
    pub wallpaper: String,
    pub floor: String,
    pub pieces: Vec<Placed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedPiece {
    pub piece: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogPiece {
    pub key: String,
    pub width: u32,
    pub depth: u32,
    /// Other pieces may stand on a rug.
    pub rug: bool,
    pub recipe: Vec<PocketItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseResponse {
    /// Tiles per side of the square room.
    pub room: u32,
    pub layout: HouseLayout,
    pub owned: Vec<OwnedPiece>,
    pub catalog: Vec<CatalogPiece>,
    pub wallpapers: Vec<String>,
    pub floors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CraftRequest {
    pub piece: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CraftResponse {
    pub house: HouseResponse,
    pub pocket: PocketResponse,
}

/// Someone else's house, to look at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitResponse {
    pub room: u32,
    pub layout: HouseLayout,
}
