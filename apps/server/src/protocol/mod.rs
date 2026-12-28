//! Wire types shared by the server and the client core.
//!
//! Every message is defined here exactly once, so a breaking change fails to
//! compile on both sides. The crate depends only on `serde` and `uuid` and
//! compiles to every target, including wasm.

pub mod activity;
pub mod ai;
pub mod calendar;
pub mod contact;
pub mod document;
pub mod household;
pub mod import;
pub mod inventory;
pub mod meal;
pub mod money;
pub mod note;
pub mod online;
pub mod pantry;
pub mod profile;
pub mod rest;
pub mod secret;
pub mod shopping;
pub mod task;
pub mod types;
pub mod wishlist;

// The game's wire types and the Hub's live in crates both apps share (#297).
pub use game::protocol::{avatar, battle, boost, house, quest, recipe, town, world};
pub use hub_protocol::{error, hub};

pub use error::{ApiError, ErrorCode};
pub use types::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId};
pub use uuid::Uuid;

/// Version of the wire protocol, sent when a client checks its session.
///
/// Bump it on any change an older peer cannot understand.
pub const PROTOCOL_VERSION: u32 = 6;

/// Oldest client version the server still accepts.
pub const MIN_PROTOCOL_VERSION: u32 = 2;

/// Longest message body, in Unicode scalar values.
pub const MAX_MESSAGE_CHARS: usize = 4000;

/// Longest email address, in Unicode scalar values.
pub const MAX_EMAIL_CHARS: usize = 254;

/// Fewest characters in a password.
pub const MIN_PASSWORD_CHARS: usize = 8;

/// Most characters in a password. Bcrypt reads 72 bytes at most, so the server
/// refuses a longer password, which with characters of several bytes may have
/// fewer characters than this.
pub const MAX_PASSWORD_CHARS: usize = 72;

/// Default size of a history page.
pub const DEFAULT_PAGE_SIZE: u32 = 50;

/// Largest history page the server returns.
pub const MAX_PAGE_SIZE: u32 = 200;
