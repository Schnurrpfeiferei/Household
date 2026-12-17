//! The Hub (#281): one central server that self-hosted instances may connect
//! to, for leaderboards, async PvP and shared events.
//!
//! An instance is never trusted, because its owner controls its database. So
//! the Hub ranks only what it computed or checked itself. Every call is a
//! `POST {HUB_PATH}/{method}` with a JSON body, signed with the instance's
//! Ed25519 key in the headers below; only [`REGISTER`] is unsigned.
//!
//! What is signed is [`signed_text`]: the method, the time, a nonce and the
//! SHA-256 of the body, so a call cannot be replayed or moved to another
//! method.

use serde::{Deserialize, Serialize};

/// Where the Hub answers. A server that is not a Hub answers 404 here.
pub const HUB_PATH: &str = "/api/hub";

pub fn hub_call_path(method: &str) -> String {
    format!("{HUB_PATH}/{method}")
}

/// What an instance serves so that the Hub can check it owns its domain: the
/// challenge the Hub gave at registration, as plain text.
pub const WELL_KNOWN_PATH: &str = "/.well-known/household-hub";

/// The instance's id at the Hub.
pub const HEADER_INSTANCE: &str = "x-hub-instance";
/// Milliseconds since 1970, when the call was signed.
pub const HEADER_TIME: &str = "x-hub-time";
/// A value the instance uses once.
pub const HEADER_NONCE: &str = "x-hub-nonce";
/// The Ed25519 signature of [`signed_text`], in base64.
pub const HEADER_SIGNATURE: &str = "x-hub-signature";

/// How far the time of a call may be from the Hub's clock.
pub const MAX_CLOCK_SKEW_MS: u64 = 5 * 60 * 1000;
/// Days after the domain check in which an instance has no ranked access.
pub const PROBATION_DAYS: u64 = 7;
/// The longest nonce.
pub const MAX_NONCE_CHARS: usize = 64;

/// What the signature covers. `body_sha256` is the lower-case hex SHA-256 of
/// the body as sent.
pub fn signed_text(method: &str, time_ms: u64, nonce: &str, body_sha256: &str) -> String {
    format!("household-hub/1\n{method}\n{time_ms}\n{nonce}\n{body_sha256}")
}

/// Unsigned: tells the Hub about an instance and its public key.
pub const REGISTER: &str = "register";
/// Asks the Hub to read [`WELL_KNOWN_PATH`] on the instance's domain.
pub const VERIFY: &str = "verify";
/// The instance as the Hub sees it ([`InstanceStatus`]).
pub const STATUS: &str = "status";

/// Registers an instance. A domain that is registered already keeps its old
/// key until the new one passes the domain check, so nobody can take over a
/// domain they do not control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterInstance {
    /// The host name the instance is reached at, such as `home.example.org`.
    pub domain: String,
    /// The admin's contact address at the Hub.
    pub email: String,
    /// A name for the instance that others see.
    pub name: String,
    /// The Ed25519 public key, 32 bytes in base64.
    pub public_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registered {
    pub instance: u64,
    /// What [`WELL_KNOWN_PATH`] must serve.
    pub challenge: String,
}

/// An instance as the Hub sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceStatus {
    pub instance: u64,
    pub domain: String,
    pub name: String,
    /// The domain check passed.
    pub verified: bool,
    /// Until when it has no ranked access; none before the domain check.
    pub probation_until_ms: Option<u64>,
    /// Verified and out of probation: its people count in ranked play.
    pub ranked: bool,
}

/// An instance in the Hub admin's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubInstance {
    pub id: u64,
    pub domain: String,
    pub name: String,
    pub email: String,
    pub created_at_ms: u64,
    pub verified_at_ms: Option<u64>,
    pub probation_until_ms: Option<u64>,
    pub banned: bool,
    pub ban_reason: Option<String>,
    /// How often its data failed a plausibility check.
    pub flags: u32,
    /// The Hub itself, as an instance of its own.
    pub local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubInstancesResponse {
    pub instances: Vec<HubInstance>,
}

/// Bans an instance as a whole: all its calls are refused, and its domain and
/// email cannot register again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanInstance {
    pub reason: String,
}

pub const ADMIN_INSTANCES_PATH: &str = "/api/admin/hub/instances";

pub fn admin_ban_path(instance: u64) -> String {
    format!("{ADMIN_INSTANCES_PATH}/{instance}/ban")
}

pub fn admin_unban_path(instance: u64) -> String {
    format!("{ADMIN_INSTANCES_PATH}/{instance}/unban")
}

/// The longest ban reason.
pub const MAX_BAN_REASON_CHARS: usize = 500;
/// The longest instance name.
pub const MAX_INSTANCE_NAME_CHARS: usize = 60;

/// Links a person of the instance to the Hub, or renames them. `player` is
/// the person's id on the instance; the Hub never learns more about them
/// than the public name.
pub const PLAYER: &str = "player";
/// Forgets a person and all the Hub keeps about them.
pub const LEAVE: &str = "leave";

/// The longest public name at the Hub.
pub const MAX_PUBLIC_NAME_CHARS: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkPlayer {
    pub player: u64,
    pub name: String,
}

/// A call about one person of the instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRef {
    pub player: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkedPlayer {
    /// The person's id at the Hub.
    pub id: u64,
    /// What friends type to find them.
    pub friend_code: String,
}
