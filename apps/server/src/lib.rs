//! Household's REST API, built on Laravel for Rust.

pub mod app;
pub mod config;
pub mod http;
pub mod rate_limit;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod testing;

pub use app::configure;
pub use services::{HouseholdService, ServiceConfig, ServiceError};
