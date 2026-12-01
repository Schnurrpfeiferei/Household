use protocol::rest::RegistrationMode;
use protocol::{ChannelId, Uuid};
use serde::{Deserialize, Serialize};

use i18n::Language;

use crate::view::{Appearance, Destination};

/// User input and lifecycle notifications sent by a shell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// Restore the previous session, if any. Send once at startup.
    Init,
    /// Sign in with an existing account.
    Login {
        email: String,
        password: String,
    },
    /// Create an account and sign in. The first account on a server is its
    /// admin.
    Register {
        email: String,
        password: String,
    },
    /// Signing out also ends the session on the server.
    Logout,
    ChangePassword {
        current_password: String,
        new_password: String,
    },
    SelectChannel {
        channel: ChannelId,
    },
    /// The composer text of the selected channel changed.
    SetDraft {
        text: String,
    },
    SendMessage {
        channel: ChannelId,
        text: String,
    },
    /// Send a failed message again.
    RetryMessage {
        nonce: Uuid,
    },
    /// Drop a failed message.
    DiscardMessage {
        nonce: Uuid,
    },
    /// Show one more page of older messages, fetching it if needed.
    LoadOlder,
    /// Choose which range of the selected channel the view model carries:
    /// `limit` messages ending `skip_newest` messages before the newest.
    SetWindow {
        skip_newest: u32,
        limit: u32,
    },
    /// The app returned to the foreground. Reconnects at once, because the OS
    /// may have killed the socket without telling anyone.
    Foreground,
    /// The app moved to the background. Closes the socket.
    Background,
    DismissError,
    /// Show another screen.
    Navigate {
        to: Destination,
    },
    /// Show what the path of an address names. For shells with addresses:
    /// send after `Init` and whenever the address changes.
    OpenAddress {
        path: String,
    },
    /// Change who may register. Ignored unless the admin sees the current
    /// setting.
    SetRegistration {
        registration: RegistrationMode,
    },
    SetAppearance {
        appearance: Appearance,
    },
    /// The device's preferred languages as BCP 47 tags, most preferred first.
    /// Send at startup, before `Init`, and whenever they change.
    SetDeviceLanguages {
        languages: Vec<String>,
    },
    /// Show the apps in this language, or follow the device with `None`.
    /// Saved on this device.
    ChooseLanguage {
        language: Option<Language>,
    },
}
