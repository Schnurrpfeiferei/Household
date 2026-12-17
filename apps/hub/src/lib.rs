//! The Household Hub (#298): the central server that self-hosted household
//! servers may connect to, with its own database and its own admin dashboard.
//! It shares the game rules and the wire types of its calls with the household
//! server through `crates/game` and `crates/hub-protocol`.

#![forbid(unsafe_code)]

mod app;
pub mod config;
pub mod http;
pub mod models;
pub mod routes;
pub mod testing;

pub use app::{configure, create};
