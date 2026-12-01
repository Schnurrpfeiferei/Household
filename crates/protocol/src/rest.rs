//! Request/response work: login, channel list and history pages.

use serde::{Deserialize, Serialize};

use crate::{Channel, ChannelId, Sequenced, User};

pub const HEALTH_PATH: &str = "/health";
pub const LOGIN_PATH: &str = "/api/login";
pub const REGISTER_PATH: &str = "/api/register";
pub const LOGOUT_PATH: &str = "/api/logout";
pub const PASSWORD_PATH: &str = "/api/password";
/// Admin only. Everyone else gets the answer for a path that does not exist.
pub const SETTINGS_PATH: &str = "/api/admin/settings";
pub const CHANNELS_PATH: &str = "/api/channels";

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
    /// Decided by the server. Shells may use it to show admin pages, never to
    /// grant anything.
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelsResponse {
    pub channels: Vec<Channel>,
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
