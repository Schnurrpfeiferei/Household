//! Request/response work: login, channel list and history pages.

use serde::{Deserialize, Serialize};

use crate::{Channel, ChannelId, Sequenced, User};

pub const HEALTH_PATH: &str = "/health";
pub const LOGIN_PATH: &str = "/api/login";
pub const CHANNELS_PATH: &str = "/api/channels";

/// Path of a channel's history page, including the query string.
pub fn history_path(channel: ChannelId, before: Option<u64>, limit: u32) -> String {
    let mut path = format!("{CHANNELS_PATH}/{channel}/messages?limit={limit}");
    if let Some(before) = before {
        path.push_str(&format!("&before={before}"));
    }
    path
}

/// Development login: a user name is enough. There are no passwords.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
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
