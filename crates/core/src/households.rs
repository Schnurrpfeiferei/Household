//! The spaces a person can switch between, the household of the current one,
//! and an opened household invite. No I/O happens here, and nothing here grants
//! anything: the server checks every request.

use i18n::{Texts, Value};
use protocol::household::{
    Household, HouseholdDetails, InvitePreview, MAX_HOUSEHOLD_NAME_CHARS, Role,
};
use protocol::{ErrorCode, UserId};

use crate::invite::Invites;
use crate::notice::Notice;
use crate::profile::Device;
use crate::view::{
    AvatarView, ConfirmView, HouseholdView, JoinStep, JoinView, MemberRow, SpaceChoice, SpacesView,
};

/// The most avatars a space shows.
const MOST_AVATARS: usize = 3;

fn avatar(id: UserId, name: &str) -> AvatarView {
    let initials: String = name.chars().take(2).flat_map(char::to_uppercase).collect();
    AvatarView {
        initials: if initials.is_empty() {
            "·".to_owned()
        } else {
            initials
        },
        tone: (id.0 % 4) as u8,
    }
}

/// The path of a household invite link. The token follows as the fragment, as
/// for a server invite.
pub(crate) const JOIN_ADDRESS: &str = "/join";

/// Longer than any token the server makes.
const MAX_TOKEN_CHARS: usize = 128;

/// The token of a household invite link, whether the web app's address, a link
/// of the `household` scheme or only the path. `None` for anything else.
pub(crate) fn token_of(link: &str) -> Option<&str> {
    let (address, token) = link.trim().split_once('#')?;
    let address = address.strip_suffix('/').unwrap_or(address);
    let joins = address.ends_with(JOIN_ADDRESS) || address == "household://join";
    let plausible = (1..=MAX_TOKEN_CHARS).contains(&token.len())
        && token.chars().all(|c| c.is_ascii_alphanumeric());
    (joins && plausible).then_some(token)
}

/// A new household's name, trimmed, if the server would take it.
pub(crate) fn usable_name(name: &str) -> Option<&str> {
    let name = name.trim();
    let usable = (1..=MAX_HOUSEHOLD_NAME_CHARS).contains(&name.chars().count())
        && !name.chars().any(char::is_control);
    usable.then_some(name)
}

/// Something that takes a second step, because it cannot be taken back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Confirm {
    Leave,
    Remove(UserId),
}

#[derive(Debug, Default)]
pub(crate) struct Households {
    /// The chosen space: a household, or the personal one with `None`. Saved
    /// on the device.
    pub space: Option<u64>,
    /// As the server last listed them.
    pub list: Option<Vec<Household>>,
    /// The list is due to be fetched.
    pub stale: bool,
    pub loading: bool,
    /// The current household as last fetched.
    pub details: Option<HouseholdDetails>,
    pub details_stale: bool,
    pub loading_details: bool,
    /// Changes sent. An answer requested before the latest one is out of date.
    pub writes: u64,
    pub creating: bool,
    /// The name entered cannot be used.
    pub bad_name: bool,
    /// Changes when the forms for a name and a link should be emptied.
    pub form_revision: u64,
    /// The member being removed, oneself when leaving.
    pub removing: Option<UserId>,
    pub confirm: Option<Confirm>,
    pub invites: Invites,
    /// News about a membership.
    pub notice: Option<Notice>,
}

impl Households {
    /// The current household, if the space is one and the server listed it.
    pub fn current(&self) -> Option<&Household> {
        let list = self.list.as_ref()?;
        list.iter().find(|h| Some(h.id) == self.space)
    }

    pub fn owns_current(&self) -> bool {
        self.current().is_some_and(|h| h.role == Role::Owner)
    }

    /// Whether a change is on its way. One at a time keeps their order.
    pub fn busy(&self) -> bool {
        self.creating
            || self.removing.is_some()
            || self.invites.creating
            || self.invites.cancelling.is_some()
    }

    /// Notes that a change is on its way.
    pub fn changing(&mut self) {
        self.writes += 1;
        self.stale = true;
        self.details_stale = true;
    }

    /// Makes `space` the current one and drops what belonged to the last.
    pub fn switch(&mut self, space: Option<u64>) {
        self.space = space;
        self.details = None;
        self.details_stale = true;
        self.confirm = None;
        self.invites.list = None;
        self.invites.new_link = None;
    }

    pub fn view(
        &self,
        me: Option<&protocol::User>,
        server: &str,
        device: &Device,
        texts: &Texts,
    ) -> SpacesView {
        let personal = SpaceChoice {
            id: None,
            name: texts.get("space-personal"),
            selected: self.space.is_none(),
            avatars: me.map(|me| avatar(me.id, &me.name)).into_iter().collect(),
            more: 0,
        };
        let households = self.list.iter().flatten().map(|h| SpaceChoice {
            id: Some(h.id),
            name: h.name.clone(),
            selected: self.space == Some(h.id),
            avatars: h
                .members
                .iter()
                .take(MOST_AVATARS)
                .map(|member| avatar(member.id, &member.name))
                .collect(),
            more: u32::try_from(h.members.len().saturating_sub(MOST_AVATARS)).unwrap_or(u32::MAX),
        });
        let spaces: Vec<SpaceChoice> = std::iter::once(personal).chain(households).collect();
        let current = spaces
            .iter()
            .find(|space| space.selected)
            .map_or_else(|| texts.get("space-loading"), |space| space.name.clone());
        SpacesView {
            spaces,
            current,
            loading: self.list.is_none(),
            creating: self.creating,
            name_error: self.bad_name.then(|| {
                texts.format(
                    "household-name-error",
                    &[("max", MAX_HOUSEHOLD_NAME_CHARS.into())],
                )
            }),
            form_revision: self.form_revision,
            notice: self.notice.as_ref().map(|notice| notice.text(texts)),
            household: self.current().map(|household| {
                let me = me.map(|me| me.id);
                self.household_view(household, me, server, device, texts)
            }),
        }
    }

    fn household_view(
        &self,
        household: &Household,
        me: Option<UserId>,
        server: &str,
        device: &Device,
        texts: &Texts,
    ) -> HouseholdView {
        let owner = household.role == Role::Owner;
        let details = self
            .details
            .as_ref()
            .filter(|d| d.household.id == household.id);
        let name = |name: &str| {
            if name.is_empty() {
                texts.get("household-member-unnamed")
            } else {
                format!("@{name}")
            }
        };
        let with_name =
            |key: &str, value: String| texts.format(key, &[("name", Value::Text(value))]);
        let members: Option<Vec<MemberRow>> = details.map(|details| {
            details
                .members
                .iter()
                .map(|member| {
                    let you = Some(member.id) == me;
                    MemberRow {
                        id: member.id,
                        name: name(&member.name),
                        role: texts.get(role_key(member.role)),
                        you,
                        can_remove: owner && !you,
                        remove_label: with_name("household-remove-label", name(&member.name)),
                    }
                })
                .collect()
        });
        // The only owner stays while there is anyone to look after.
        let must_stay = owner
            && details.is_some_and(|d| {
                let mut others = d.members.iter().filter(|m| Some(m.id) != me).peekable();
                others.peek().is_some() && !others.any(|m| m.role == Role::Owner)
            });
        let alone = details.is_some_and(|d| d.members.len() == 1);
        let confirm = self.confirm.and_then(|confirm| match confirm {
            Confirm::Leave => Some(ConfirmView {
                title: with_name("household-leave-title", household.name.clone()),
                note: texts.get(if alone {
                    "household-leave-last-note"
                } else {
                    "household-leave-note"
                }),
                action: texts.get("household-leave"),
            }),
            Confirm::Remove(user) => {
                let member = details?.members.iter().find(|m| m.id == user)?;
                Some(ConfirmView {
                    title: with_name("household-remove-title", name(&member.name)),
                    note: with_name("household-remove-note", household.name.clone()),
                    action: texts.get("household-remove"),
                })
            }
        });
        HouseholdView {
            id: household.id,
            name: household.name.clone(),
            role: texts.get(role_key(household.role)),
            loading: members.is_none(),
            members,
            invites: owner.then(|| self.invites.view(device, texts)),
            share_link: self
                .invites
                .new_link
                .as_ref()
                .map(|path| format!("{}{path}", server.trim_end_matches('/'))),
            can_leave: details.is_some() && !must_stay,
            leave_note: must_stay.then(|| texts.get("error-owner-must-stay")),
            removing: self.removing,
            confirm,
        }
    }
}

fn role_key(role: Role) -> &'static str {
    match role {
        Role::Owner => "household-role-owner",
        Role::Member => "household-role-member",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OfferState {
    Checking,
    /// The link works.
    Open(InvitePreview),
    /// The server could not be asked.
    Unchecked,
    /// The link does not work, for the reason in the code.
    Refused(ErrorCode),
}

/// A household invite that was opened and not yet answered. It is kept on the
/// device, so that signing in or registering comes back to it.
#[derive(Debug)]
pub(crate) struct Offer {
    pub token: String,
    pub state: OfferState,
    pub accepting: bool,
}

impl Offer {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_owned(),
            state: OfferState::Checking,
            accepting: false,
        }
    }

    pub fn view(&self, signed_in: bool, texts: &Texts) -> JoinView {
        let (step, title, note) = match &self.state {
            OfferState::Checking => (
                JoinStep::Checking,
                texts.get("invite-title"),
                texts.get("invite-checking"),
            ),
            OfferState::Open(preview) => {
                let household = ("household", Value::Text(preview.household.clone()));
                let title = if preview.invited_by.is_empty() {
                    texts.format("join-title-unnamed", &[household])
                } else {
                    let by = Value::Text(format!("@{}", preview.invited_by));
                    texts.format("join-title", &[("name", by), household])
                };
                let (step, note) = if self.accepting {
                    (JoinStep::Joining, "join-joining")
                } else if signed_in {
                    (JoinStep::Offer, "join-note")
                } else if preview.registration_open {
                    (JoinStep::SignIn, "join-sign-in-open")
                } else {
                    (JoinStep::SignIn, "join-sign-in-invite")
                };
                (step, title, texts.get(note))
            }
            OfferState::Unchecked => (
                JoinStep::Unchecked,
                texts.get("invite-title"),
                texts.get("join-unchecked"),
            ),
            OfferState::Refused(code) => {
                let why = Notice::Server(*code).text(texts);
                let next = texts.get("invite-ask-again");
                (
                    JoinStep::Refused,
                    texts.get("invite-title"),
                    format!("{why} {next}"),
                )
            }
        };
        let dismiss = match step {
            JoinStep::Offer | JoinStep::SignIn => "join-decline",
            _ => "action-dismiss",
        };
        JoinView {
            step,
            title,
            note,
            dismiss_label: texts.get(dismiss),
            app_link: (!matches!(self.state, OfferState::Refused(_)))
                .then(|| format!("household:/{JOIN_ADDRESS}#{}", self.token)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::token_of;

    #[test]
    fn only_household_invite_links_hold_a_token() {
        for link in [
            "https://home.example/join#abc123",
            " http://localhost:5173/join/#abc123 ",
            "household://join#abc123",
            "/join#abc123",
        ] {
            assert_eq!(token_of(link), Some("abc123"), "{link}");
        }
        for link in [
            "abc123",
            "https://home.example/invite#abc123",
            "https://home.example/join#",
            "https://home.example/join#a b",
            "https://home.example/join?abc123",
        ] {
            assert_eq!(token_of(link), None, "{link}");
        }
    }
}
