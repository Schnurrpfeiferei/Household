//! Settings of ours. Laravel's own sections (database, CORS, server) are files
//! here too, where the starter has them; their variables are in the framework's
//! configuration guide.

mod api;
mod app;
mod cors;
mod database;
mod server;

pub use api::{ApiLimits, TrustedProxies};
pub use server::DEFAULT_PORT;
