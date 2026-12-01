//! Mirrors of the core's view models for spaces, households and invites.

use app_core as core;

/// A person as a coloured circle with their initials.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct AvatarView {
    pub initials: String,
    /// Which of the four area colours, from 0 to 3.
    pub tone: u8,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SpaceChoice {
    /// `None` is the personal space.
    pub id: Option<u64>,
    pub name: String,
    pub selected: bool,
    pub avatars: Vec<AvatarView>,
    /// How many more people there are than `avatars` shows.
    pub more: u32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SpacesView {
    /// The personal space first, then the households.
    pub spaces: Vec<SpaceChoice>,
    /// The name of the current space.
    pub current: String,
    pub loading: bool,
    pub creating: bool,
    pub name_error: Option<String>,
    /// Empty the fields for a name and a link when this changes.
    pub form_revision: u64,
    pub notice: Option<String>,
    pub household: Option<HouseholdView>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HouseholdView {
    pub id: u64,
    pub name: String,
    /// One's own role, in words.
    pub role: String,
    pub members: Option<Vec<MemberRow>>,
    pub loading: bool,
    /// Present for owners.
    pub invites: Option<InvitesView>,
    /// The whole address of the link just created.
    pub share_link: Option<String>,
    pub can_leave: bool,
    pub leave_note: Option<String>,
    /// The member being removed, oneself when leaving.
    pub removing: Option<u64>,
    /// A question to answer before something that cannot be taken back.
    pub confirm: Option<ConfirmView>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MemberRow {
    pub id: u64,
    pub name: String,
    pub role: String,
    pub you: bool,
    pub can_remove: bool,
    pub remove_label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ConfirmView {
    pub title: String,
    pub note: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct InvitesView {
    /// The open invites, newest first.
    pub list: Option<Vec<InviteRow>>,
    pub creating: bool,
    pub cancelling: Option<u64>,
    pub validity: Vec<ValidityChoice>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct InviteRow {
    pub id: u64,
    pub created: String,
    pub expires: String,
    pub cancel_label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ValidityChoice {
    pub days: u32,
    pub label: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum JoinStep {
    Checking,
    /// Accept or decline.
    Offer,
    /// Show the sign-in form along with the invite.
    SignIn,
    Joining,
    Unchecked,
    Refused,
}

/// A household invite that was opened, shown instead of the app.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct JoinView {
    pub step: JoinStep,
    pub title: String,
    pub note: String,
    pub dismiss_label: String,
}

impl From<core::SpacesView> for SpacesView {
    fn from(value: core::SpacesView) -> Self {
        let core::SpacesView {
            spaces,
            current,
            loading,
            creating,
            name_error,
            form_revision,
            notice,
            household,
        } = value;
        Self {
            spaces: spaces
                .into_iter()
                .map(
                    |core::SpaceChoice {
                         id,
                         name,
                         selected,
                         avatars,
                         more,
                     }| SpaceChoice {
                        id,
                        name,
                        selected,
                        avatars: avatars
                            .into_iter()
                            .map(|core::AvatarView { initials, tone }| AvatarView {
                                initials,
                                tone,
                            })
                            .collect(),
                        more,
                    },
                )
                .collect(),
            current,
            loading,
            creating,
            name_error,
            form_revision,
            notice,
            household: household.map(Into::into),
        }
    }
}

impl From<core::HouseholdView> for HouseholdView {
    fn from(value: core::HouseholdView) -> Self {
        let core::HouseholdView {
            id,
            name,
            role,
            members,
            loading,
            invites,
            share_link,
            can_leave,
            leave_note,
            removing,
            confirm,
        } = value;
        Self {
            id,
            name,
            role,
            members: members.map(|members| members.into_iter().map(Into::into).collect()),
            loading,
            invites: invites.map(Into::into),
            share_link,
            can_leave,
            leave_note,
            removing: removing.map(|user| user.0),
            confirm: confirm.map(
                |core::ConfirmView {
                     title,
                     note,
                     action,
                 }| ConfirmView {
                    title,
                    note,
                    action,
                },
            ),
        }
    }
}

impl From<core::MemberRow> for MemberRow {
    fn from(value: core::MemberRow) -> Self {
        let core::MemberRow {
            id,
            name,
            role,
            you,
            can_remove,
            remove_label,
        } = value;
        Self {
            id: id.0,
            name,
            role,
            you,
            can_remove,
            remove_label,
        }
    }
}

impl From<core::InvitesView> for InvitesView {
    fn from(value: core::InvitesView) -> Self {
        let core::InvitesView {
            list,
            // The household's own loading covers it.
            loading: _,
            creating,
            cancelling,
            // The household carries the whole address.
            new_link: _,
            validity,
        } = value;
        Self {
            list: list.map(|list| {
                list.into_iter()
                    .map(
                        |core::InviteRow {
                             id,
                             created,
                             expires,
                             cancel_label,
                         }| InviteRow {
                            id,
                            created,
                            expires,
                            cancel_label,
                        },
                    )
                    .collect()
            }),
            creating,
            cancelling,
            validity: validity
                .into_iter()
                .map(
                    |core::ValidityChoice {
                         days,
                         label,
                         is_default,
                     }| ValidityChoice {
                        days,
                        label,
                        is_default,
                    },
                )
                .collect(),
        }
    }
}

impl From<core::JoinView> for JoinView {
    fn from(value: core::JoinView) -> Self {
        use core::JoinStep as S;
        let core::JoinView {
            step,
            title,
            note,
            dismiss_label,
            // Only the web app offers to open a mobile app.
            app_link: _,
        } = value;
        Self {
            step: match step {
                S::Checking => JoinStep::Checking,
                S::Offer => JoinStep::Offer,
                S::SignIn => JoinStep::SignIn,
                S::Joining => JoinStep::Joining,
                S::Unchecked => JoinStep::Unchecked,
                S::Refused => JoinStep::Refused,
            },
            title,
            note,
            dismiss_label,
        }
    }
}
