//! Secret server settings that the admin may replace or remove (#44).
//!
//! They are write-only: the server says whether one is set, never what it is,
//! and no answer, page or log ever holds a value. Only the admin may use these
//! paths; everyone else gets the answer for a path that does not exist.

use serde::{Deserialize, Serialize};

/// Admin only: the state of every secret the admin may replace.
pub const SECRETS_PATH: &str = "/api/admin/secrets";

/// The secrets the admin may replace or remove. The server also keeps others
/// that it obtains itself; those are not listed and not reachable here.
pub const ADMIN_SECRET_NAMES: &[&str] =
    &["ai_key_parsing", "ai_key_vision", "ai_key_transcription"];

/// The longest secret the server stores, in characters.
pub const MAX_SECRET_CHARS: usize = 8192;

/// What the server knows about a secret, never the secret itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretStatus {
    NotSet,
    Set,
    /// Stored, but the key in the environment cannot open it. Entering the
    /// secret again fixes it.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretState {
    pub name: String,
    pub status: SecretStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretsResponse {
    /// Whether the operator gave the server `SECRETS_KEY`. Without it no
    /// secret can be saved.
    pub key_configured: bool,
    pub secrets: Vec<SecretState>,
}

/// A change to one secret. Leaving it alone means sending nothing.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum SecretChange {
    Replace { value: String },
    Clear,
}

// A secret must not reach a log through `{:?}`.
impl std::fmt::Debug for SecretChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Replace { .. } => f.write_str("Replace { value: [redacted] }"),
            Self::Clear => f.write_str("Clear"),
        }
    }
}
