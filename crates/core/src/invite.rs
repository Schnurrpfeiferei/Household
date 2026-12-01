//! Invite links: the one that was opened, and the admin's own. No I/O happens
//! here.

use i18n::{Texts, Value};
use protocol::ErrorCode;
use protocol::rest::{DEFAULT_INVITE_DAYS, Invite};

use crate::notice::{Notice, Reason};
use crate::profile::Device;
use crate::view::{InviteRow, InviteStep, InviteView, InvitesView, ValidityChoice};

/// The path of an invite link. The token follows as the fragment, which a
/// browser never sends to a server, so it is in no server's log.
pub(crate) const INVITE_ADDRESS: &str = "/invite";

/// The times the admin can choose from, in days.
const VALIDITY_DAYS: [u32; 3] = [1, DEFAULT_INVITE_DAYS, 30];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkState {
    Checking,
    /// Registering may use the link. The server has the last word.
    Open,
    /// The link does not work, for the reason in the code.
    Refused(ErrorCode),
}

/// An invite link that was opened.
#[derive(Debug)]
pub(crate) struct Joining {
    pub token: String,
    pub state: LinkState,
}

impl Joining {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_owned(),
            state: LinkState::Checking,
        }
    }

    pub fn view(&self, signed_in: bool, texts: &Texts) -> InviteView {
        let (step, note) = match self.state {
            _ if signed_in => (InviteStep::SignedIn, texts.get("invite-signed-in")),
            LinkState::Checking => (InviteStep::Checking, texts.get("invite-checking")),
            LinkState::Open => (InviteStep::Register, texts.get("invite-welcome")),
            LinkState::Refused(code) => {
                let why = Notice::Server(code).text(texts);
                let next = texts.get("invite-ask-again");
                (InviteStep::Refused, format!("{why} {next}"))
            }
        };
        InviteView { step, note }
    }
}

/// The code of a reason that says an invite link does not work.
pub(crate) fn refusal(reason: Reason) -> Option<ErrorCode> {
    match reason {
        Reason::Code(
            code @ (ErrorCode::InviteUnknown
            | ErrorCode::InviteUsed
            | ErrorCode::InviteExpired
            | ErrorCode::InviteCancelled),
        ) => Some(code),
        _ => None,
    }
}

/// The invites of the admin page.
#[derive(Debug, Default)]
pub(crate) struct Invites {
    /// The open ones as the server last listed them.
    pub list: Option<Vec<Invite>>,
    /// The list on hand needs no fetching.
    pub fresh: bool,
    pub loading: bool,
    pub creating: bool,
    /// The invite being cancelled.
    pub cancelling: Option<u64>,
    /// Changes sent. A list requested before the latest one is out of date.
    pub writes: u64,
    /// The path of the link just created. The server cannot tell it again.
    pub new_link: Option<String>,
}

impl Invites {
    /// Whether the list is due and nothing is on its way.
    pub fn wants_list(&self) -> bool {
        !self.fresh && !self.loading && !self.creating && self.cancelling.is_none()
    }

    /// Notes that a change is on its way.
    pub fn changing(&mut self) {
        self.writes += 1;
        self.fresh = false;
    }

    pub fn view(&self, device: &Device, texts: &Texts) -> InvitesView {
        let when = |key: &str, ms: u64| {
            let date = device.date_time(ms, texts).unwrap_or_default();
            texts.format(key, &[("date", Value::Text(date))])
        };
        let list = self.list.as_ref().map(|list| {
            list.iter()
                .map(|invite| InviteRow {
                    id: invite.id,
                    created: when("admin-invite-created", invite.created_at_ms),
                    expires: when("admin-invite-expires", invite.expires_at_ms),
                    cancel_label: when("admin-invite-cancel-label", invite.created_at_ms),
                })
                .collect()
        });
        InvitesView {
            list,
            loading: self.loading,
            creating: self.creating,
            cancelling: self.cancelling,
            new_link: self.new_link.clone(),
            validity: VALIDITY_DAYS
                .into_iter()
                .map(|days| ValidityChoice {
                    days,
                    label: texts.format("admin-invite-days", &[("count", days.into())]),
                    is_default: days == DEFAULT_INVITE_DAYS,
                })
                .collect(),
        }
    }
}
