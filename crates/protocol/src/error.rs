use serde::{Deserialize, Serialize};

/// Machine-readable error codes used by both REST and WebSocket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Unauthorized,
    VersionMismatch,
    UnknownChannel,
    BadRequest,
    EmptyMessage,
    MessageTooLong,
    RateLimited,
    Internal,
    /// A code added by a newer peer.
    #[serde(other)]
    Unknown,
}

/// Body of every non-2xx REST response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}
