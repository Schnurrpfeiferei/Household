//! What the household server and the Hub say to each other (#297): the wire
//! types of the Hub's calls (`hub`) and the Ed25519 signatures that prove which
//! instance sent a call (`signing`). Both apps build on this crate, so a change
//! to a call fails to compile on both sides.

#![forbid(unsafe_code)]

pub mod hub;
pub mod signing;

// The wire types name the game's types as siblings of `hub`.
pub use game::protocol::{battle, house, quest, recipe};
