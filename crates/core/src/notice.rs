//! Errors the core reports, kept as values and put into words only when the
//! view model is built, so that they follow a change of language.

use i18n::{Texts, Value};
use protocol::ErrorCode;

use crate::profile::Problem;

/// Why a request to the server failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    Unreachable,
    /// An error status without a body the core understood.
    Status(u16),
    /// A reply that could not be decoded.
    Unreadable,
    Code(ErrorCode),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Notice {
    LoadHouseholds(Reason),
    CreateHousehold(Reason),
    RemoveMember(Reason),
    AcceptInvite(Reason),
    /// A pasted link that is no household invite link.
    NotAnInviteLink,
    /// The name of the household just joined.
    Joined(String),
    /// The name of a household this person was removed from.
    NoLongerMember(String),
    SavedSession,
    SignInRefused,
    SignInFailed(Reason),
    LoadChannels(Reason),
    LoadMessages(Reason),
    LoadSettings(Reason),
    SaveSettings(Reason),
    LoadInvites(Reason),
    CreateInvite(Reason),
    CancelInvite(Reason),
    CheckInvite(Reason),
    LoadProfile(Reason),
    SaveProfile(Reason),
    ProfileSaved,
    SessionExpired,
    /// A change to a task that the server refused, so that it was dropped.
    TaskRefused(Reason),
    /// A task that was not made, and why.
    TaskNotMade(ErrorCode),
    /// A change to a contact that the server refused, so that it was dropped.
    ContactRefused(Reason),
    /// A contact that was not saved, and why.
    ContactNotSaved(ErrorCode),
    /// A change to an inventory item that the server refused, so that it was dropped.
    ItemRefused(Reason),
    /// An inventory item that was not saved, and why.
    ItemNotSaved(ErrorCode),
    /// A change to a note that the server refused, so that it was dropped.
    NoteRefused(Reason),
    /// A note that was not saved, and why.
    NoteNotSaved(ErrorCode),
    /// A change to a calendar entry that the server refused.
    EntryRefused(Reason),
    /// An entry that was not made or saved, and why.
    EntryNotMade(ErrorCode),
    PasswordChanged,
    /// A change of password that was refused.
    PasswordRefused,
    /// A message longer than the limit, which is given.
    MessageLimit(usize),
    UpdateRequired,
    Server(ErrorCode),
}

impl Notice {
    pub fn text(&self, texts: &Texts) -> String {
        let with_reason = |key: &str, reason: Reason| {
            texts.format(key, &[("reason", Value::Text(reason.text(texts)))])
        };
        let with_name =
            |key: &str, name: &str| texts.format(key, &[("name", Value::Text(name.to_owned()))]);
        match *self {
            Self::LoadHouseholds(reason) => with_reason("error-load-households", reason),
            Self::CreateHousehold(reason) => with_reason("error-create-household", reason),
            Self::RemoveMember(reason) => with_reason("error-remove-member", reason),
            Self::AcceptInvite(reason) => with_reason("error-accept-invite", reason),
            Self::NotAnInviteLink => texts.get("error-not-an-invite-link"),
            Self::Joined(ref name) => with_name("info-joined", name),
            Self::NoLongerMember(ref name) => with_name("info-no-longer-member", name),
            Self::SavedSession => texts.get("error-saved-session"),
            Self::SignInRefused => texts.get("error-sign-in-refused"),
            Self::SignInFailed(reason) => with_reason("error-sign-in-failed", reason),
            Self::LoadChannels(reason) => with_reason("error-load-channels", reason),
            Self::LoadMessages(reason) => with_reason("error-load-messages", reason),
            Self::LoadSettings(reason) => with_reason("error-load-settings", reason),
            Self::SaveSettings(reason) => with_reason("error-save-settings", reason),
            Self::LoadInvites(reason) => with_reason("error-load-invites", reason),
            Self::CreateInvite(reason) => with_reason("error-create-invite", reason),
            Self::CancelInvite(reason) => with_reason("error-cancel-invite", reason),
            Self::CheckInvite(reason) => with_reason("error-check-invite", reason),
            Self::LoadProfile(reason) => with_reason("error-load-profile", reason),
            Self::SaveProfile(reason) => with_reason("error-save-profile", reason),
            Self::ProfileSaved => texts.get("info-profile-saved"),
            Self::SessionExpired => texts.get("error-session-expired"),
            Self::TaskRefused(reason) => with_reason("error-task-refused", reason),
            Self::TaskNotMade(code) => texts.get(match code {
                ErrorCode::NoteTooLong => "error-task-note",
                ErrorCode::NoteEmpty => "error-note-empty",
                ErrorCode::NoteTextTooLong => "error-note-text",
                ErrorCode::InvalidInterval => "error-task-interval",
                ErrorCode::InvalidColor => "error-entry-color",
                ErrorCode::InvalidDueDay => "error-task-due",
                ErrorCode::InvalidContactEmail => "error-contact-email",
                ErrorCode::InvalidContactPhone => "error-contact-phone",
                ErrorCode::ContactFieldTooLong => "error-contact-long",
                ErrorCode::InvalidAssignee => "error-task-assignee",
                _ => "error-task-title",
            }),
            Self::ContactRefused(reason) => with_reason("error-contact-refused", reason),
            Self::ContactNotSaved(code) => texts.get(match code {
                ErrorCode::InvalidContactEmail => "error-contact-email",
                ErrorCode::InvalidContactPhone => "error-contact-phone",
                ErrorCode::ContactFieldTooLong => "error-contact-long",
                _ => "error-contact-name",
            }),
            Self::ItemRefused(reason) => with_reason("error-item-refused", reason),
            Self::ItemNotSaved(code) => texts.get(match code {
                ErrorCode::InvalidItemQuantity => "error-item-quantity",
                ErrorCode::ItemFieldTooLong => "error-item-long",
                _ => "error-item-name",
            }),
            Self::NoteRefused(reason) => with_reason("error-note-refused", reason),
            Self::NoteNotSaved(code) => texts.get(match code {
                ErrorCode::NoteEmpty => "error-note-empty",
                ErrorCode::NoteTextTooLong => "error-note-text",
                _ => "error-note-title",
            }),
            Self::EntryRefused(reason) => with_reason("error-entry-refused", reason),
            Self::EntryNotMade(code) => texts.get(match code {
                ErrorCode::InvalidColor => "error-entry-color",
                ErrorCode::InvalidDueDay => "error-entry-day",
                _ => "error-entry-title",
            }),
            Self::PasswordChanged => texts.get("info-password-changed"),
            Self::PasswordRefused => texts.get("error-password-refused"),
            Self::MessageLimit(max) => texts.format("error-message-limit", &[("max", max.into())]),
            Self::UpdateRequired => texts.get("error-update-required"),
            Self::Server(code) => describe(code, texts),
        }
    }
}

impl Reason {
    fn text(self, texts: &Texts) -> String {
        match self {
            Self::Unreachable => texts.get("reason-unreachable"),
            Self::Status(status) => texts.format(
                "reason-status",
                // A status code, not a quantity: no digit grouping.
                &[("status", Value::Text(status.to_string()))],
            ),
            Self::Unreadable => texts.get("reason-unreadable"),
            Self::Code(code) => describe(code, texts),
        }
    }
}

fn describe(code: ErrorCode, texts: &Texts) -> String {
    if let Some(problem) = Problem::from_code(code) {
        return texts.get(problem.key());
    }
    texts.get(match code {
        ErrorCode::UnknownChannel => "error-unknown-channel",
        ErrorCode::EmptyMessage => "error-empty-message",
        ErrorCode::MessageTooLong => "error-message-too-long",
        ErrorCode::RateLimited => "error-rate-limited",
        ErrorCode::BadRequest => "error-bad-request",
        ErrorCode::Unauthorized => "error-session-expired",
        ErrorCode::VersionMismatch => "error-update-required",
        ErrorCode::InvalidCredentials => "error-sign-in-refused",
        ErrorCode::RegistrationClosed => "error-registration-closed",
        ErrorCode::EmailTaken => "error-email-taken",
        ErrorCode::InviteUnknown => "error-invite-unknown",
        ErrorCode::InviteUsed => "error-invite-used",
        ErrorCode::InviteExpired => "error-invite-expired",
        ErrorCode::InviteCancelled => "error-invite-cancelled",
        ErrorCode::OwnerMustStay => "error-owner-must-stay",
        ErrorCode::NotOwner => "error-not-owner",
        ErrorCode::InvalidEmail => "error-invalid-email",
        ErrorCode::WeakPassword => "error-weak-password",
        ErrorCode::InvalidSetting => "error-bad-request",
        ErrorCode::InvalidAssignee => "error-task-assignee",
        ErrorCode::InvalidDueDay => "error-task-due",
        ErrorCode::NoteTooLong => "error-task-note",
        ErrorCode::InvalidContactEmail => "error-contact-email",
        ErrorCode::InvalidContactPhone => "error-contact-phone",
        ErrorCode::ContactFieldTooLong => "error-contact-long",
        ErrorCode::InvalidItemQuantity => "error-item-quantity",
        ErrorCode::ItemFieldTooLong => "error-item-long",
        ErrorCode::NoteEmpty => "error-note-empty",
        ErrorCode::NoteTextTooLong => "error-note-text",
        ErrorCode::InvalidInterval => "error-task-interval",
        ErrorCode::InvalidColor => "error-entry-color",
        // The profile's own codes are described above.
        ErrorCode::HandleTaken
        | ErrorCode::InvalidHandle
        | ErrorCode::InvalidName
        | ErrorCode::InvalidBirthday
        | ErrorCode::BirthdayInFuture
        | ErrorCode::PictureTooLarge
        | ErrorCode::NotAnImage
        | ErrorCode::NotFound
        | ErrorCode::Internal
        | ErrorCode::Unknown => "error-server",
    })
}
