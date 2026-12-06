//! What the actor does for households: spaces, members, invite links and the
//! invite that was opened.

use protocol::household::{
    self, CreateHouseholdRequest, Household, HouseholdDetails, HouseholdInviteRequest,
    HouseholdsResponse, InvitePreview,
};
use protocol::rest::{CreateInviteRequest, CreatedInvite};
use protocol::{ErrorCode, UserId};

use super::{Actor, Failure, Msg};
use crate::households::{Confirm, JOIN_ADDRESS, Offer, OfferState, token_of, usable_name};
use crate::invite;
use crate::notice::{Notice, Reason};
use crate::view::Destination;

/// The chosen space on the device: a household's id.
const SPACE_KEY: &str = "space";
/// The token of the household invite that waits for an answer. A secret, so it
/// is kept in the keychain.
const OFFER_KEY: &str = "household_invite";

/// An answer from the server that belongs to the current session.
pub(crate) enum Reply {
    Listed {
        /// [`Households::writes`](crate::households::Households) when the
        /// request was sent.
        writes: u64,
        result: Result<HouseholdsResponse, Failure>,
    },
    Read {
        writes: u64,
        household: u64,
        result: Result<HouseholdDetails, Failure>,
    },
    Created(Result<Household, Failure>),
    Removed {
        household: u64,
        member: UserId,
        result: Result<(), Failure>,
    },
    InviteCreated {
        household: u64,
        result: Result<CreatedInvite, Failure>,
    },
    InviteCancelled {
        household: u64,
        invite: u64,
        result: Result<(), Failure>,
    },
    Accepted {
        token: String,
        result: Result<Household, Failure>,
    },
}

impl Actor {
    /// Takes up the space and the unanswered invite saved on this device.
    pub(super) async fn restore_households(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(SPACE_KEY).await {
            self.households.space = saved.parse().ok();
        }
        if let Ok(Some(token)) = self.deps.keychain.get(OFFER_KEY).await {
            self.offer = Some(Offer::new(&token));
            self.check_offer();
        }
    }

    /// Forgets what belongs to the person who signed out on purpose.
    pub(super) async fn forget_households(&mut self) {
        self.households.space = None;
        if let Err(e) = self.deps.storage.remove(SPACE_KEY).await {
            tracing::warn!(error = %e, "could not forget the space");
        }
        self.drop_offer().await;
    }

    async fn save_space(&self) {
        let saved = match self.households.space {
            Some(id) => self.deps.storage.set(SPACE_KEY, &id.to_string()).await,
            None => self.deps.storage.remove(SPACE_KEY).await,
        };
        if let Err(e) = saved {
            tracing::warn!(error = %e, "could not save the space");
        }
    }

    // ---- the opened invite ------------------------------------------------

    /// Shows the invite of a link. `false` if it is no household invite link.
    pub(super) async fn open_offer(&mut self, link: &str) -> bool {
        let Some(token) = token_of(link) else {
            return false;
        };
        self.error = None;
        self.households.notice = None;
        // A server invite that was open gives way to this link.
        self.navigation.joining = None;
        self.offer = Some(Offer::new(token));
        if let Err(e) = self.deps.keychain.set(OFFER_KEY, token).await {
            tracing::warn!(error = %e, "could not keep the invite");
        }
        self.check_offer();
        true
    }

    pub(super) fn check_offer(&mut self) {
        let Some(offer) = &mut self.offer else {
            return;
        };
        offer.state = OfferState::Checking;
        let token = offer.token.clone();
        let body = serde_json::to_string(&HouseholdInviteRequest {
            token: token.clone(),
        });
        let request = self.post(household::INVITE_CHECK_PATH, body, false);
        self.call(request, move |result| Msg::OfferChecked { token, result });
    }

    pub(super) fn offer_checked(&mut self, token: &str, result: Result<InvitePreview, Failure>) {
        let Some(offer) = &mut self.offer else {
            return;
        };
        if offer.token != token || offer.state != OfferState::Checking {
            return;
        }
        offer.state = match result {
            Ok(preview) => OfferState::Open(preview),
            Err(failure) => {
                let reason = match failure {
                    Failure::Unauthorized => Reason::Status(401),
                    Failure::Other(reason) => reason,
                };
                match invite::refusal(reason) {
                    Some(code) => OfferState::Refused(code),
                    None => {
                        self.error = Some(Notice::CheckInvite(reason));
                        OfferState::Unchecked
                    }
                }
            }
        };
    }

    pub(super) fn accept_offer(&mut self) {
        if self.token.is_none() {
            return;
        }
        let Some(offer) = &mut self.offer else {
            return;
        };
        if offer.accepting || !matches!(offer.state, OfferState::Open(_)) {
            return;
        }
        offer.accepting = true;
        let token = offer.token.clone();
        self.error = None;
        self.households.changing();
        let body = serde_json::to_string(&HouseholdInviteRequest {
            token: token.clone(),
        });
        let request = self.post(household::INVITE_ACCEPT_PATH, body, true);
        self.call_households(request, move |result| Reply::Accepted { token, result });
    }

    /// Declines the invite, or puts away one that does not work. The link
    /// itself stays as it was.
    pub(super) async fn drop_offer(&mut self) {
        self.offer = None;
        if let Err(e) = self.deps.keychain.remove(OFFER_KEY).await {
            tracing::warn!(error = %e, "could not forget the invite");
        }
    }

    // ---- spaces and the current household ---------------------------------

    pub(super) async fn select_space(&mut self, space: Option<u64>) {
        let listed = |id: u64| {
            let list = self.households.list.iter().flatten();
            list.into_iter().any(|h| h.id == id)
        };
        if self.token.is_none()
            || self.households.space == space
            || space.is_some_and(|id| !listed(id))
        {
            return;
        }
        self.error = None;
        self.households.notice = None;
        self.households.switch(space);
        self.save_space().await;
        self.ensure_data();
    }

    /// Asks for the list again, and for the household if it is on screen.
    pub(super) fn refresh_households(&mut self) {
        self.households.stale = true;
        self.households.details_stale = true;
    }

    /// Fetches what is out of date.
    pub(super) fn ensure_households(&mut self) {
        let households = &self.households;
        if households.busy() {
            return;
        }
        let writes = households.writes;
        if households.stale && !households.loading {
            self.households.loading = true;
            let request = self.get(household::HOUSEHOLDS_PATH);
            self.call_households(request, move |result| Reply::Listed { writes, result });
        }
        if self.navigation.destination() == Destination::Household
            && self.households.details_stale
            && !self.households.loading_details
            && let Some(id) = self.households.current().map(|h| h.id)
        {
            self.households.loading_details = true;
            let request = self.get(&household::household_path(id));
            self.call_households(request, move |result| Reply::Read {
                writes,
                household: id,
                result,
            });
        }
    }

    pub(super) fn create_household(&mut self, name: &str) {
        if self.token.is_none() || self.households.busy() {
            return;
        }
        self.error = None;
        self.households.notice = None;
        let Some(name) = usable_name(name) else {
            self.households.bad_name = true;
            return;
        };
        self.households.bad_name = false;
        self.households.creating = true;
        self.households.changing();
        let body = serde_json::to_string(&CreateHouseholdRequest {
            name: name.to_owned(),
        });
        let request = self.post(household::HOUSEHOLDS_PATH, body, true);
        self.call_households(request, Reply::Created);
    }

    /// Asks before leaving or removing someone, if that is allowed.
    pub(super) fn ask(&mut self, confirm: Confirm) {
        let me = self.chat.me.as_ref().map(|me| me.id);
        let allowed = match confirm {
            Confirm::Leave => self.households.current().is_some(),
            Confirm::Remove(user) => self.households.owns_current() && Some(user) != me,
        };
        if allowed && !self.households.busy() {
            self.error = None;
            self.households.notice = None;
            self.households.confirm = Some(confirm);
        }
    }

    pub(super) fn confirm(&mut self) {
        let Some(confirm) = self.households.confirm else {
            return;
        };
        let Some(me) = self.chat.me.as_ref().map(|me| me.id) else {
            return;
        };
        let Some(id) = self.households.current().map(|h| h.id) else {
            return;
        };
        if self.households.busy() {
            return;
        }
        let member = match confirm {
            Confirm::Leave => me,
            Confirm::Remove(user) => user,
        };
        self.households.confirm = None;
        self.households.removing = Some(member);
        self.households.changing();
        let request = self.delete(&household::member_path(id, member));
        self.call_households(request, move |result| Reply::Removed {
            household: id,
            member,
            result,
        });
    }

    pub(super) fn create_household_invite(&mut self, valid_days: u32) {
        let Some(id) = self.households.current().map(|h| h.id) else {
            return;
        };
        if !self.households.owns_current() || self.households.busy() {
            return;
        }
        self.error = None;
        self.households.notice = None;
        self.households.invites.new_link = None;
        self.households.invites.creating = true;
        self.households.changing();
        let body = serde_json::to_string(&CreateInviteRequest {
            valid_days: Some(valid_days),
        });
        let request = self.post(&household::invites_path(id), body, true);
        self.call_households(request, move |result| Reply::InviteCreated {
            household: id,
            result,
        });
    }

    pub(super) fn cancel_household_invite(&mut self, invite: u64) {
        let Some(id) = self.households.current().map(|h| h.id) else {
            return;
        };
        if !self.households.owns_current() || self.households.busy() {
            return;
        }
        self.error = None;
        self.households.notice = None;
        self.households.invites.cancelling = Some(invite);
        self.households.changing();
        let request = self.delete(&household::invite_path(id, invite));
        self.call_households(request, move |result| Reply::InviteCancelled {
            household: id,
            invite,
            result,
        });
    }

    // ---- answers ------------------------------------------------------------

    pub(super) async fn household_reply(&mut self, reply: Reply) {
        match reply {
            Reply::Listed { writes, result } => {
                self.households.loading = false;
                match result {
                    Ok(response) if writes == self.households.writes => {
                        self.households.stale = false;
                        self.listed(response.households).await;
                    }
                    // Too old to use; asked again below.
                    Ok(_) => {}
                    // The next tick or visit tries again.
                    Err(failure) => {
                        return self.rest_failed(Notice::LoadHouseholds, failure).await;
                    }
                }
            }
            Reply::Read {
                writes,
                household,
                result,
            } => {
                self.households.loading_details = false;
                // An answer about a space that was left behind is dropped.
                let current = self.households.space == Some(household);
                match result {
                    Ok(details) if current && writes == self.households.writes => {
                        self.households.details_stale = false;
                        self.households.invites.list = Some(details.invites.clone());
                        self.households.details = Some(details);
                    }
                    Ok(_) => {}
                    // No longer a member; the list will say so.
                    Err(Failure::Other(Reason::Code(ErrorCode::NotFound))) => {
                        self.households.stale = true;
                        self.households.details_stale = false;
                    }
                    Err(failure) => {
                        return self.rest_failed(Notice::LoadHouseholds, failure).await;
                    }
                }
            }
            Reply::Created(result) => {
                self.households.creating = false;
                match result {
                    Ok(household) => {
                        self.households.form_revision += 1;
                        self.enter(household).await;
                    }
                    // It may exist all the same; the list will show it.
                    Err(failure) => self.rest_failed(Notice::CreateHousehold, failure).await,
                }
            }
            Reply::Removed {
                household,
                member,
                result,
            } => {
                self.households.removing = None;
                match result {
                    Ok(()) => self.removed(household, member).await,
                    Err(failure) => self.rest_failed(Notice::RemoveMember, failure).await,
                }
            }
            Reply::InviteCreated { household, result } => {
                self.households.invites.creating = false;
                match result {
                    // A link for a space or page that was left is not kept.
                    Ok(created)
                        if self.households.space == Some(household)
                            && self.navigation.destination() == Destination::Household =>
                    {
                        let link = format!("{JOIN_ADDRESS}#{}", created.token);
                        self.households.invites.new_link = Some(link);
                        if let Some(list) = &mut self.households.invites.list {
                            list.insert(0, created.invite);
                        }
                    }
                    Ok(_) => {}
                    Err(failure) => self.rest_failed(Notice::CreateInvite, failure).await,
                }
            }
            Reply::InviteCancelled {
                household,
                invite,
                result,
            } => {
                self.households.invites.cancelling = None;
                match result {
                    Ok(()) if self.households.space == Some(household) => {
                        if let Some(list) = &mut self.households.invites.list {
                            list.retain(|each| each.id != invite);
                        }
                        // The link on show may be the one that no longer works.
                        self.households.invites.new_link = None;
                    }
                    Ok(()) => {}
                    Err(failure) => self.rest_failed(Notice::CancelInvite, failure).await,
                }
            }
            Reply::Accepted { token, result } => self.accepted(&token, result).await,
        }
        self.ensure_data();
    }

    /// Takes the server's list, and falls back to the personal space if the
    /// current household is not on it.
    async fn listed(&mut self, list: Vec<Household>) {
        let gone = self
            .households
            .space
            .filter(|id| !list.iter().any(|h| h.id == *id));
        if gone.is_some() {
            // Only news to someone who had seen it here.
            if let Some(name) = self.households.current().map(|h| h.name.clone()) {
                self.households.notice = Some(Notice::NoLongerMember(name));
            }
            self.households.switch(None);
        }
        self.households.list = Some(list);
        if gone.is_some() {
            self.save_space().await;
        }
        self.tasks_households().await;
        self.contacts_households().await;
        self.items_households().await;
        self.notes_households().await;
        self.calendar_households().await;
    }

    /// Adds a household the account just got into and switches to it.
    async fn enter(&mut self, household: Household) {
        let id = household.id;
        let list = self.households.list.get_or_insert_default();
        if !list.iter().any(|h| h.id == id) {
            list.push(household);
        }
        self.households.switch(Some(id));
        self.save_space().await;
        self.tasks_households().await;
        self.contacts_households().await;
        self.items_households().await;
        self.notes_households().await;
        self.calendar_households().await;
    }

    async fn removed(&mut self, household: u64, member: UserId) {
        if self.chat.me.as_ref().is_some_and(|me| me.id == member) {
            if let Some(list) = &mut self.households.list {
                list.retain(|h| h.id != household);
            }
            if self.households.space == Some(household) {
                self.households.switch(None);
                self.save_space().await;
            }
        } else if let Some(details) = &mut self.households.details
            && details.household.id == household
        {
            details.members.retain(|m| m.id != member);
        }
    }

    async fn accepted(&mut self, token: &str, result: Result<Household, Failure>) {
        // Another link may have been opened meanwhile.
        let open = self.offer.as_ref().is_some_and(|o| o.token == token);
        match result {
            Ok(household) => {
                if open {
                    self.drop_offer().await;
                    self.navigate(|navigation| navigation.go(Destination::Household));
                    self.households.notice = Some(Notice::Joined(household.name.clone()));
                }
                self.enter(household).await;
            }
            Err(failure) => {
                if let Some(offer) = self.offer.as_mut().filter(|_| open) {
                    offer.accepting = false;
                    if let Failure::Other(reason) = &failure
                        && let Some(code) = invite::refusal(*reason)
                    {
                        offer.state = OfferState::Refused(code);
                        return;
                    }
                }
                self.rest_failed(Notice::AcceptInvite, failure).await;
            }
        }
    }

    fn call_households<T, F>(&self, request: Result<platform::HttpRequest, Failure>, reply: F)
    where
        T: serde::de::DeserializeOwned + 'static,
        F: FnOnce(Result<T, Failure>) -> Reply + platform::MaybeSend + 'static,
    {
        let session = self.session;
        self.call(request, move |result| Msg::Households {
            session,
            reply: reply(result),
        });
    }
}
