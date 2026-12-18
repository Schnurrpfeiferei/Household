//! Household's server, built on Laravel for Rust: the REST API for the apps and
//! the pages of its own frontend.

mod app;
pub mod config;
pub mod http;
pub mod hub;
pub mod import;
pub mod protocol;
pub mod rate_limit;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod testing;

// The game rules live in a crate the Hub shares (#297).
pub use game::{battle, dungeons, house, quests, town, world};

pub use app::{configure, create};
pub use services::{DocumentSettings, HouseholdService, Secret, ServiceConfig, ServiceError};
