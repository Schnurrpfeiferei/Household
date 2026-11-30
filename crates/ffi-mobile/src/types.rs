//! Mirrors of the core's types, so that the core never depends on UniFFI. The
//! conversions are exhaustive: a new field or variant in the core fails to
//! compile here.
//!
//! Names avoid clashes with Android's `ViewModel` and Swift's keywords.

use app_core as core;

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum Connection {
    LoggedOut,
    SigningIn,
    Connecting,
    Online,
    Reconnecting { attempt: u32 },
    Offline,
    UpdateRequired,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct UserRow {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChannelRow {
    pub id: u64,
    pub name: String,
    pub selected: bool,
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum Delivery {
    Sent,
    Sending,
    Failed,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MessageRow {
    /// Stable identity for list diffing.
    pub key: String,
    pub author: String,
    pub text: String,
    pub sent_at_ms: u64,
    pub mine: bool,
    pub status: Delivery,
    pub seq: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HouseholdSnapshot {
    pub connection: Connection,
    pub me: Option<UserRow>,
    pub last_username: String,
    pub channels: Vec<ChannelRow>,
    pub selected_channel: Option<u64>,
    /// A window onto the selected channel, so that long histories do not
    /// cross the FFI boundary on every change.
    pub messages: Vec<MessageRow>,
    pub has_older: bool,
    pub has_newer: bool,
    pub loading: bool,
    pub draft: String,
    /// Overwrite the text field only when this changes.
    pub draft_revision: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum HouseholdEvent {
    Start,
    Login { username: String },
    Logout,
    SelectChannel { channel: u64 },
    SetDraft { text: String },
    SendMessage { channel: u64, text: String },
    RetryMessage { key: String },
    DiscardMessage { key: String },
    LoadOlder,
    SetWindow { skip_newest: u32, limit: u32 },
    Foreground,
    Background,
    DismissError,
}

impl HouseholdEvent {
    /// `None` if a message key is not one the core produced.
    pub(crate) fn into_core(self) -> Option<core::Event> {
        use core::{ChannelId, Event};
        Some(match self {
            Self::Start => Event::Init,
            Self::Login { username } => Event::Login { username },
            Self::Logout => Event::Logout,
            Self::SelectChannel { channel } => Event::SelectChannel {
                channel: ChannelId(channel),
            },
            Self::SetDraft { text } => Event::SetDraft { text },
            Self::SendMessage { channel, text } => Event::SendMessage {
                channel: ChannelId(channel),
                text,
            },
            Self::RetryMessage { key } => Event::RetryMessage {
                nonce: key.parse().ok()?,
            },
            Self::DiscardMessage { key } => Event::DiscardMessage {
                nonce: key.parse().ok()?,
            },
            Self::LoadOlder => Event::LoadOlder,
            Self::SetWindow { skip_newest, limit } => Event::SetWindow { skip_newest, limit },
            Self::Foreground => Event::Foreground,
            Self::Background => Event::Background,
            Self::DismissError => Event::DismissError,
        })
    }
}

impl From<core::ConnectionState> for Connection {
    fn from(state: core::ConnectionState) -> Self {
        use core::ConnectionState as S;
        match state {
            S::LoggedOut => Self::LoggedOut,
            S::SigningIn => Self::SigningIn,
            S::Connecting => Self::Connecting,
            S::Online => Self::Online,
            S::Reconnecting { attempt } => Self::Reconnecting { attempt },
            S::Offline => Self::Offline,
            S::UpdateRequired => Self::UpdateRequired,
        }
    }
}

impl From<core::DeliveryStatus> for Delivery {
    fn from(status: core::DeliveryStatus) -> Self {
        use core::DeliveryStatus as S;
        match status {
            S::Sent => Self::Sent,
            S::Sending => Self::Sending,
            S::Failed => Self::Failed,
        }
    }
}

impl From<core::ViewModel> for HouseholdSnapshot {
    fn from(vm: core::ViewModel) -> Self {
        let core::ViewModel {
            connection,
            me,
            last_username,
            channels,
            selected_channel,
            messages,
            has_older,
            has_newer,
            loading,
            draft,
            draft_revision,
            error,
        } = vm;
        Self {
            connection: connection.into(),
            me: me.map(|core::UserRow { id, name }| UserRow { id: id.0, name }),
            last_username,
            channels: channels
                .into_iter()
                .map(
                    |core::ChannelRow {
                         id,
                         name,
                         selected,
                         unread,
                     }| ChannelRow {
                        id: id.0,
                        name,
                        selected,
                        unread,
                    },
                )
                .collect(),
            selected_channel: selected_channel.map(|id| id.0),
            messages: messages
                .into_iter()
                .map(
                    |core::MessageRow {
                         key,
                         author,
                         text,
                         sent_at_ms,
                         mine,
                         status,
                         seq,
                     }| MessageRow {
                        key,
                        author,
                        text,
                        sent_at_ms,
                        mine,
                        status: status.into(),
                        seq,
                    },
                )
                .collect(),
            has_older,
            has_newer,
            loading,
            draft,
            draft_revision,
            error,
        }
    }
}
