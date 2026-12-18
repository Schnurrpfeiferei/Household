//! Towns (#314): every person decorates their own island. The server keeps
//! the decorations each person placed and checks them against the catalog
//! (`crate::town`); the island itself (land, water, houses) is the app's map.

use serde::{Deserialize, Serialize};

pub const TOWN_PATH: &str = "/api/town";

/// A placed decoration: where it stands on the island, in metres from the
/// village square, and which way it looks, in eighths of a turn (0 to 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TownPiece {
    pub piece: String,
    pub x: f64,
    pub z: f64,
    pub turn: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TownLayout {
    pub pieces: Vec<TownPiece>,
}

/// A decoration that can be placed, and the group the editor shows it in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TownCatalogPiece {
    pub key: String,
    pub group: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TownResponse {
    pub layout: TownLayout,
    pub catalog: Vec<TownCatalogPiece>,
    /// The most decorations one town holds.
    pub max: u32,
}
