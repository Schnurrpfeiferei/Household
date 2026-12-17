//! What the household server and the Hub say to each other (#297): the wire
//! types of the Hub's calls (`hub`), the error body both answer with (`error`),
//! the Ed25519 signatures that prove which instance sent a call (`signing`),
//! and the Hub's checks of what an instance sends (`pvp`, `raid`, `season`,
//! `social`), which an instance may run first. Both apps build on this crate, so a change
//! to a call fails to compile on both sides.

#![forbid(unsafe_code)]

pub mod error;
pub mod hub;
pub mod pvp;
pub mod raid;
pub mod season;
pub mod signing;
pub mod social;

// The wire types name the game's types as siblings of `hub`.
pub use game::protocol::{battle, house, quest, recipe};
