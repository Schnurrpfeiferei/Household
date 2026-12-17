//! Settings of ours. Laravel's own sections (database, CORS, server) are files
//! here too, where the starter has them; their variables are in the framework's
//! configuration guide.

mod api;
mod app;
mod cors;
mod database;
mod documents;
mod hub;
mod imports;
mod secrets;
mod server;

pub use api::{ApiLimits, TrustedProxies};
pub use documents::Documents;
pub use hub::Hub;
pub use imports::{Imports, VideoTools};
pub use secrets::Secrets;
pub use server::DEFAULT_PORT;
