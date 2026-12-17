//! The world's pocket (#255): what a person found on the island, and which
//! spots they already used today. Gathering names a spot and the item; the
//! server checks the item fits the spot and gives each spot once a day.

use serde::{Deserialize, Serialize};

pub const WORLD_POCKET_PATH: &str = "/api/world/pocket";
pub const WORLD_GATHER_PATH: &str = "/api/world/gather";

/// One kind of thing in the pocket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PocketItem {
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PocketResponse {
    /// The server's day (UTC), on which `gathered` resets.
    pub day: String,
    /// What the person holds, by item key.
    pub items: Vec<PocketItem>,
    /// The spots used today, which look picked until tomorrow.
    pub gathered: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatherRequest {
    /// `<kind>:<name>`, such as `fruit:12` or `fish:pier:2`.
    pub spot: String,
    pub item: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatherResponse {
    /// False when the spot was already used today: nothing was added.
    pub added: bool,
    pub pocket: PocketResponse,
}
