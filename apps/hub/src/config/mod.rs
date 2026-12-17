//! Settings of ours (`Hub`), and Laravel's own sections where the starter
//! has them.

mod app;
mod cors;
mod database;
mod hub;
mod server;

pub use hub::Hub;
pub use server::DEFAULT_PORT;
