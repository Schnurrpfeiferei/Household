//! Household's server, built on Laravel for Rust: the REST API for the apps and
//! the pages of its own frontend.

mod app;
pub mod battle;
pub mod config;
pub mod dungeons;
pub mod house;
pub mod http;
pub mod hub;
pub mod import;
pub mod protocol;
pub mod quests;
pub mod rate_limit;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod testing;
pub mod world;

pub use app::{configure, create};
pub use services::{DocumentSettings, HouseholdService, Secret, ServiceConfig, ServiceError};
