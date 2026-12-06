//! Households: people who share things. Everything here but looking at an
//! invite link needs a session, and a household that the caller is not a member
//! of is answered like one that does not exist.

use serde::{Deserialize, Serialize};

use crate::protocol::UserId;
use crate::protocol::rest::Invite;

/// Lists one's households and creates them.
pub const HOUSEHOLDS_PATH: &str = "/api/households";
/// Asks what a household invite link is for. Open to everyone who has the
/// link. The token travels in the body, as for server invites.
pub const INVITE_CHECK_PATH: &str = "/api/household-invite";
/// Joins the household of an invite link, with the signed-in account.
pub const INVITE_ACCEPT_PATH: &str = "/api/household-invite/accept";

/// Longest household name, in Unicode scalar values.
pub const MAX_HOUSEHOLD_NAME_CHARS: usize = 60;

/// Path of one household: its members, and for owners its open invites.
pub fn household_path(household: u64) -> String {
    format!("{HOUSEHOLDS_PATH}/{household}")
}

/// Path of one member, to remove them, or to leave oneself.
pub fn member_path(household: u64, user: UserId) -> String {
    format!("{HOUSEHOLDS_PATH}/{household}/members/{user}")
}

/// Path of a household's invites, to create one. Owners only.
pub fn invites_path(household: u64) -> String {
    format!("{HOUSEHOLDS_PATH}/{household}/invites")
}

/// Path of one invite, to cancel it. Owners only.
pub fn invite_path(household: u64, invite: u64) -> String {
    format!("{HOUSEHOLDS_PATH}/{household}/invites/{invite}")
}

/// Path of a user's profile picture, for the caller and everyone who shares a
/// household with them. Anyone else is answered as if there were none.
pub fn member_picture_path(user: UserId) -> String {
    format!("/api/users/{user}/picture")
}

/// What a member may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Invites and removes members.
    Owner,
    /// Also how a role added by a newer server is read: it grants nothing.
    #[serde(other)]
    Member,
}

/// A household as one of its members sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Household {
    pub id: u64,
    pub name: String,
    /// The caller's own role.
    pub role: Role,
    /// Everyone in it, in the order they joined, so that a list of households
    /// can show who is in each. Older servers send none.
    #[serde(default)]
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: UserId,
    /// The handle, or empty before one is chosen.
    pub name: String,
    pub role: Role,
    /// The first name, for the letters shown without a picture. Absent before
    /// one is chosen, and from older servers.
    #[serde(default)]
    pub first_name: Option<String>,
    /// Changes with every new picture; absent without one, and from older
    /// servers. Read the file with [`member_picture_path`].
    #[serde(default)]
    pub picture: Option<u64>,
}

/// The caller's households, in the order they joined them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdsResponse {
    pub households: Vec<Household>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateHouseholdRequest {
    /// From 1 to [`MAX_HOUSEHOLD_NAME_CHARS`] characters.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdDetails {
    pub household: Household,
    /// In the order they joined.
    pub members: Vec<Member>,
    /// The invites that still work, newest first. Empty for anyone but an
    /// owner.
    pub invites: Vec<Invite>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdInviteRequest {
    pub token: String,
}

/// What a working invite link offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitePreview {
    /// The household's name.
    pub household: String,
    /// The handle of whoever created the link, or empty without one.
    pub invited_by: String,
    /// Whether someone without an account may register on this server, or
    /// needs an invite from its admin first.
    pub registration_open: bool,
}
