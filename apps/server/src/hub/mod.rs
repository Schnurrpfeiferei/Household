//! The rules of the Hub (#281): pure functions with no storage, so that they
//! are easy to test. The Hub's service applies them; instances use the same
//! code to sign their calls.

pub mod pvp;
pub mod raid;
pub mod season;
pub use hub_protocol::signing;
