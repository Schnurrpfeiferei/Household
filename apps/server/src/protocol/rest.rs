//! Request/response work: login, channel list and history pages.

use serde::{Deserialize, Serialize};

use crate::protocol::{Channel, ChannelId, Sequenced, User};

pub const HEALTH_PATH: &str = "/health";
pub const LOGIN_PATH: &str = "/api/login";
pub const REGISTER_PATH: &str = "/api/register";
pub const LOGOUT_PATH: &str = "/api/logout";
pub const PASSWORD_PATH: &str = "/api/password";
/// Who the token in the request belongs to. Lets a client that saved its token
/// learn its account and whether it is the admin, and also tells it whether
/// the server speaks its protocol version.
pub const SESSION_PATH: &str = "/api/session";
/// Admin only. Everyone else gets the answer for a path that does not exist.
pub const SETTINGS_PATH: &str = "/api/admin/settings";
/// Admin only, like [`SETTINGS_PATH`]: lists and creates server invites.
pub const INVITES_PATH: &str = "/api/admin/invites";
/// Asks whether an invite link still works. Open to everyone who has the link.
/// The token travels in the body, never in an address, so that it is not logged.
pub const INVITE_CHECK_PATH: &str = "/api/invite";
pub const CHANNELS_PATH: &str = "/api/channels";

/// Days a new invite works for, unless the admin chooses otherwise.
pub const DEFAULT_INVITE_DAYS: u32 = 7;

/// The longest an invite may work for.
pub const MAX_INVITE_DAYS: u32 = 365;

/// Path of one invite, to cancel it. Admin only.
pub fn invite_path(id: u64) -> String {
    format!("{INVITES_PATH}/{id}")
}

/// Path of a channel's history page, including the query string.
pub fn history_path(channel: ChannelId, before: Option<u64>, limit: u32) -> String {
    let mut path = format!("{CHANNELS_PATH}/{channel}/messages?limit={limit}");
    if let Some(before) = before {
        path.push_str(&format!("&before={before}"));
    }
    path
}

/// Who may create an account.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistrationMode {
    /// Anyone may register.
    Open,
    /// Only through an invite link. The first account is always allowed.
    #[default]
    Invite,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Same fields as [`LoginRequest`]; the first account becomes the admin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    /// The token of an invite link, which registering uses up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
    /// Decided by the server. Shells may use it to show admin pages, never to
    /// grant anything.
    pub is_admin: bool,
}

/// Query parameters of a session request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionQuery {
    /// The protocol version the client speaks. A server that does not support
    /// it answers `426` with [`crate::protocol::ErrorCode::VersionMismatch`].
    pub version: Option<u32>,
}

/// The account behind a session token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionResponse {
    pub user: User,
    /// Decided by the server, like [`LoginResponse::is_admin`]. A server that
    /// does not say grants nothing.
    #[serde(default)]
    pub is_admin: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerSettings {
    pub registration: RegistrationMode,
}

/// An invite that still works, as the admin sees it. It carries no token: the
/// server keeps only a hash of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invite {
    pub id: u64,
    pub created_at_ms: u64,
    pub expires_at_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateInviteRequest {
    /// From 1 to [`MAX_INVITE_DAYS`]; [`DEFAULT_INVITE_DAYS`] if absent.
    #[serde(default)]
    pub valid_days: Option<u32>,
}

/// The only reply that ever holds an invite's token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedInvite {
    pub token: String,
    pub invite: Invite,
}

/// The open invites, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitesResponse {
    pub invites: Vec<Invite>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckInviteRequest {
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelsResponse {
    pub channels: Vec<Channel>,
}

/// Body of a request to send a message to a channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendRequest {
    pub text: String,
    /// Idempotency key: sending the same nonce again never creates a second
    /// message, and returns the first.
    pub nonce: crate::protocol::Uuid,
}

/// Query parameters of a history request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryQuery {
    /// Only messages with a smaller sequence number.
    pub before: Option<u64>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryResponse {
    /// Oldest first.
    pub messages: Vec<Sequenced>,
    pub has_more: bool,
}
