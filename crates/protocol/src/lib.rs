//! Wire types shared by the server and the client core.
//!
//! Every message is defined here exactly once, so a breaking change fails to
//! compile on both sides. The crate depends only on `serde` and `uuid` and
//! compiles to every target, including wasm.

pub mod contact;
pub mod calendar;
pub mod error;
pub mod household;
pub mod note;
pub mod profile;
pub mod rest;
pub mod task;
pub mod types;
pub mod ws;

pub use error::{ApiError, ErrorCode};
pub use types::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId};
pub use uuid::Uuid;
pub use ws::{ClientMsg, ServerMsg};

/// Version of the wire protocol, sent in the WebSocket handshake.
///
/// Bump it on any change an older peer cannot understand.
pub const PROTOCOL_VERSION: u32 = 2;

/// Oldest client version the server still accepts.
pub const MIN_PROTOCOL_VERSION: u32 = 2;

/// Longest message body, in Unicode scalar values.
pub const MAX_MESSAGE_CHARS: usize = 4000;

/// Longest email address, in Unicode scalar values.
pub const MAX_EMAIL_CHARS: usize = 254;

/// Fewest characters in a password.
pub const MIN_PASSWORD_CHARS: usize = 8;

/// Most characters in a password, so hashing cannot be used to burn CPU.
pub const MAX_PASSWORD_CHARS: usize = 256;

/// Default size of a history page.
pub const DEFAULT_PAGE_SIZE: u32 = 50;

/// Largest history page the server returns.
pub const MAX_PAGE_SIZE: u32 = 200;
