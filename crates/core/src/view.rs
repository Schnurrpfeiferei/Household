//! View models: plain data that crosses FFI and serialises for the web.

use i18n::Language;
use protocol::rest::RegistrationMode;

pub use crate::view::profile::{
    ChoiceRow, OnboardingStep, OnboardingView, ProfileErrors, ProfileView, RegionSetting,
    RegionView, SettingView,
};

mod profile;
use protocol::{ChannelId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConnectionState {
    #[default]
    LoggedOut,
    SigningIn,
    Connecting,
    Online,
    Reconnecting {
        attempt: u32,
    },
    /// Disconnected on purpose while the app is in the background.
    Offline,
    /// The server rejected this build's protocol version.
    UpdateRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserRow {
    pub id: UserId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelRow {
    pub id: ChannelId,
    pub name: String,
    pub selected: bool,
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    /// Stored by the server.
    Sent,
    /// Waiting for the server to confirm it.
    Sending,
    /// Rejected. The user may retry or discard it.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageRow {
    /// Stable identity for list diffing: the message nonce.
    pub key: String,
    pub author: String,
    pub text: String,
    pub sent_at_ms: u64,
    pub mine: bool,
    pub status: DeliveryStatus,
    /// Server sequence number, once the core has received the message back.
    pub seq: Option<u64>,
}

/// The screen the shell draws once somebody is signed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    #[default]
    Today,
    Kitchen,
    Money,
    Home,
    Settings,
    /// One's own profile.
    Profile,
    /// Examples of the design system's components.
    Components,
    /// Server-wide settings. Only the web app draws it, and the view model
    /// names it only for the admin.
    Admin,
}

/// Which colour theme to draw. `System` follows the device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    /// The value kept in device storage.
    pub(crate) fn saved(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub(crate) fn from_saved(saved: &str) -> Option<Self> {
        [Self::System, Self::Light, Self::Dark]
            .into_iter()
            .find(|appearance| appearance.saved() == saved)
    }
}

/// What the admin page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminView {
    /// Who may register; `None` while the server has not said.
    pub registration: Option<RegistrationMode>,
    /// The settings are being fetched.
    pub loading: bool,
    /// A change is on its way to the server.
    pub saving: bool,
    pub invites: InvitesView,
}

/// The server invites of the admin page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitesView {
    /// The open invites, newest first; `None` while the server has not said.
    pub list: Option<Vec<InviteRow>>,
    /// The list is being fetched.
    pub loading: bool,
    /// A new invite is being created.
    pub creating: bool,
    /// The invite being cancelled.
    pub cancelling: Option<u64>,
    /// The path and fragment of the link just created, to follow the web app's
    /// own origin. Shown until dismissed or the page is left.
    pub new_link: Option<String>,
    /// How long a new link can work.
    pub validity: Vec<ValidityChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteRow {
    pub id: u64,
    /// When it was created, in words.
    pub created: String,
    /// When it stops working, in words.
    pub expires: String,
    /// The name of its cancel button.
    pub cancel_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidityChoice {
    pub days: u32,
    pub label: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InviteStep {
    /// The server has not said yet whether the link works.
    Checking,
    /// Show the registration form.
    Register,
    /// Somebody is signed in, and the link is for a new account.
    SignedIn,
    /// The link does not work.
    Refused,
}

/// An invite link that was opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteView {
    pub step: InviteStep,
    /// What to tell the person about the link.
    pub note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewModel {
    pub connection: ConnectionState,
    pub me: Option<UserRow>,
    pub destination: Destination,
    /// The opened address names no screen this person may see. Shells with
    /// addresses draw a "not found" page instead of everything else.
    pub not_found: bool,
    /// The path of the shown screen, for shells with addresses.
    pub address: String,
    /// Present only for the admin.
    pub admin: Option<AdminView>,
    /// Present while an invite link is open. Only shells with addresses open
    /// one.
    pub invite: Option<InviteView>,
    /// Saved on this device.
    pub appearance: Appearance,
    /// The language every text is in: the chosen one, or else the device's.
    pub language: Language,
    /// The locale numbers and dates are written for, such as `de-AT`.
    pub format_locale: String,
    /// Signed in, and not yet known whether the wizard is due: show that the
    /// profile is loading instead of the app.
    pub awaiting_profile: bool,
    /// The wizard, which is shown instead of the app while present.
    pub onboarding: Option<OnboardingView>,
    /// The signed-in person's profile, once the server has sent it.
    pub profile: Option<ProfileView>,
    /// The connection state in words.
    pub status: String,
    /// Email used last time, to prefill the sign-in form.
    pub last_email: String,
    pub channels: Vec<ChannelRow>,
    pub selected_channel: Option<ChannelId>,
    /// A window onto the selected channel, oldest first.
    pub messages: Vec<MessageRow>,
    pub has_older: bool,
    pub has_newer: bool,
    /// History of the selected channel is being fetched.
    pub loading: bool,
    pub draft: String,
    /// Changes whenever the core itself replaces the draft (send, channel
    /// switch). Shells with native text fields overwrite their text only then,
    /// so that echoes of their own typing never move the cursor.
    pub draft_revision: u64,
    /// In [`language`](Self::language).
    pub error: Option<String>,
    /// Good news about something the person asked for, such as a changed
    /// password. In [`language`](Self::language).
    pub info: Option<String>,
    /// A request to change the password is on its way.
    pub changing_password: bool,
}
