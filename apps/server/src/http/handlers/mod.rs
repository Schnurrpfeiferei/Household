//! Handlers, one module for each kind of response: `api` answers the clients
//! with JSON, `admin` renders the pages of the server's own frontend.

pub mod admin;
pub mod api;
pub mod online;
