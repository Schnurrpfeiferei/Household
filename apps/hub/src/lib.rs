//! The Household Hub (#298): the central server that self-hosted household
//! servers may connect to, with its own database and its own admin dashboard.
//! It shares the game rules and the wire types of its calls with the household
//! server through `crates/game` and `crates/hub-protocol`.

#![forbid(unsafe_code)]

mod app;
pub mod config;
pub mod fetch;
pub mod http;
pub mod models;
pub mod rate_limit;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod testing;

// The shared crates under the paths the Hub's code names them by.
pub use game::{battle, house, quests, world};

/// The Hub's checks and the signing of calls (#297).
pub mod hub {
    pub use hub_protocol::{pvp, raid, season, signing, social};
}

/// The wire types the Hub speaks.
pub mod protocol {
    pub use game::protocol::{battle, house, quest, recipe};
    pub use hub_protocol::{error, hub};
}

pub use app::{configure, create};
