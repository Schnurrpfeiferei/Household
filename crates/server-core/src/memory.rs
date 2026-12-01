use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use protocol::profile::{Profile, ProfileUpdate};
use protocol::rest::{Invite, RegistrationMode};
use protocol::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId, Uuid};

use crate::store::{
    Account, DEFAULT_CHANNELS, Inserted, InviteProblem, NewMessage, Result, Store, StoreError,
};

/// Keeps everything in memory: for development and tests. Data is lost when
/// the process exits.
pub struct MemoryStore {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    accounts: Vec<Stored>,
    /// Token hash to user and expiry in Unix milliseconds.
    sessions: HashMap<String, (UserId, u64)>,
    mode: RegistrationMode,
    /// Index `i` holds the invite with id `i + 1`.
    invites: Vec<StoredInvite>,
    channels: Vec<Channel>,
    /// Index `i` holds sequence number `i + 1`.
    messages: Vec<Message>,
    nonces: HashMap<(UserId, Uuid), usize>,
}

struct StoredInvite {
    token_hash: String,
    invite: Invite,
    used: bool,
    cancelled: bool,
}

impl StoredInvite {
    fn problem(&self, now_ms: u64) -> Option<InviteProblem> {
        let expired = self.invite.expires_at_ms <= now_ms;
        InviteProblem::of(self.used, self.cancelled, expired)
    }
}

struct Stored {
    email: String,
    account: Account,
    password_hash: String,
    profile: Profile,
    picture: Option<Vec<u8>>,
    /// Pictures ever stored, so that a new one never reuses a number.
    pictures: u64,
}

impl State {
    fn sequenced(&self, index: usize) -> Sequenced {
        let mut msg = self.messages[index].clone();
        // The author goes by the current handle.
        if let Some(stored) = self
            .accounts
            .iter()
            .find(|a| a.account.user.id == msg.author.id)
        {
            msg.author = stored.account.user.clone();
        }
        Sequenced {
            seq: index as u64 + 1,
            msg,
        }
    }

    /// The position of the invite with this token, if it works.
    fn working_invite(&self, token_hash: &str, now_ms: u64) -> Result<usize> {
        let (index, invite) = self
            .invites
            .iter()
            .enumerate()
            .find(|(_, i)| i.token_hash == token_hash)
            .ok_or(InviteProblem::Unknown)?;
        match invite.problem(now_ms) {
            Some(problem) => Err(problem.into()),
            None => Ok(index),
        }
    }

    fn stored_mut(&mut self, user: UserId) -> Result<&mut Stored> {
        self.accounts
            .iter_mut()
            .find(|a| a.account.user.id == user)
            .ok_or_else(|| StoreError::Backend("no such account".into()))
    }
}

/// Applies one field of a change.
fn apply(field: &mut Option<String>, change: &Option<String>) {
    if let Some(value) = change {
        *field = (!value.is_empty()).then(|| value.clone());
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        let channels = DEFAULT_CHANNELS
            .iter()
            .zip(1..)
            .map(|(name, id)| Channel {
                id: ChannelId(id),
                name: (*name).to_owned(),
            })
            .collect();
        Self {
            state: Mutex::new(State {
                channels,
                ..State::default()
            }),
        }
    }
}

impl MemoryStore {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl Store for MemoryStore {
    async fn register(
        &self,
        email: &str,
        password_hash: &str,
        invite_hash: Option<&str>,
        now_ms: u64,
    ) -> Result<Account> {
        let mut state = self.lock();
        let first = state.accounts.is_empty();
        let invite = invite_hash
            .map(|hash| state.working_invite(hash, now_ms))
            .transpose()?;
        if invite.is_none() && !first && state.mode != RegistrationMode::Open {
            return Err(StoreError::RegistrationClosed);
        }
        if state.accounts.iter().any(|a| a.email == email) {
            return Err(StoreError::EmailTaken);
        }
        let account = Account {
            user: User {
                id: UserId(state.accounts.len() as u64 + 1),
                // Others see the handle, which a new account has not chosen.
                name: String::new(),
            },
            is_admin: first,
        };
        state.accounts.push(Stored {
            email: email.to_owned(),
            account: account.clone(),
            password_hash: password_hash.to_owned(),
            profile: Profile::default(),
            picture: None,
            pictures: 0,
        });
        if let Some(index) = invite {
            state.invites[index].used = true;
        }
        Ok(account)
    }

    async fn create_invite(
        &self,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite> {
        let mut state = self.lock();
        let invite = Invite {
            id: state.invites.len() as u64 + 1,
            created_at_ms,
            expires_at_ms,
        };
        state.invites.push(StoredInvite {
            token_hash: token_hash.to_owned(),
            invite: invite.clone(),
            used: false,
            cancelled: false,
        });
        Ok(invite)
    }

    async fn open_invites(&self, now_ms: u64) -> Result<Vec<Invite>> {
        let state = self.lock();
        Ok(state
            .invites
            .iter()
            .rev()
            .filter(|i| i.problem(now_ms).is_none())
            .map(|i| i.invite.clone())
            .collect())
    }

    async fn check_invite(&self, token_hash: &str, now_ms: u64) -> Result<()> {
        self.lock().working_invite(token_hash, now_ms)?;
        Ok(())
    }

    async fn cancel_invite(&self, id: u64, _now_ms: u64) -> Result<()> {
        let mut state = self.lock();
        let invite = state
            .invites
            .iter_mut()
            .find(|i| i.invite.id == id)
            .ok_or(StoreError::NoSuchInvite)?;
        if invite.used {
            return Err(InviteProblem::Used.into());
        }
        invite.cancelled = true;
        Ok(())
    }

    async fn credentials(&self, email: &str) -> Result<Option<(Account, String)>> {
        let state = self.lock();
        Ok(state
            .accounts
            .iter()
            .find(|a| a.email == email)
            .map(|a| (a.account.clone(), a.password_hash.clone())))
    }

    async fn password_hash(&self, user: UserId) -> Result<Option<String>> {
        let state = self.lock();
        Ok(state
            .accounts
            .iter()
            .find(|a| a.account.user.id == user)
            .map(|a| a.password_hash.clone()))
    }

    async fn change_password(
        &self,
        user: UserId,
        password_hash: &str,
        keep_token_hash: &str,
    ) -> Result<()> {
        let mut state = self.lock();
        if let Some(stored) = state
            .accounts
            .iter_mut()
            .find(|a| a.account.user.id == user)
        {
            stored.password_hash = password_hash.to_owned();
        }
        state
            .sessions
            .retain(|token, (owner, _)| *owner != user || token == keep_token_hash);
        Ok(())
    }

    async fn create_session(
        &self,
        user: UserId,
        token_hash: &str,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<()> {
        let mut state = self.lock();
        state.sessions.retain(|_, (_, expires)| *expires > now_ms);
        state
            .sessions
            .insert(token_hash.to_owned(), (user, expires_at_ms));
        Ok(())
    }

    async fn account_for_token(&self, token_hash: &str, now_ms: u64) -> Result<Option<Account>> {
        let state = self.lock();
        Ok(state
            .sessions
            .get(token_hash)
            .filter(|(_, expires)| *expires > now_ms)
            .and_then(|(id, _)| state.accounts.iter().find(|a| a.account.user.id == *id))
            .map(|a| a.account.clone()))
    }

    async fn end_session(&self, token_hash: &str) -> Result<()> {
        self.lock().sessions.remove(token_hash);
        Ok(())
    }

    async fn registration_mode(&self) -> Result<RegistrationMode> {
        Ok(self.lock().mode)
    }

    async fn set_registration_mode(&self, mode: RegistrationMode) -> Result<()> {
        self.lock().mode = mode;
        Ok(())
    }

    async fn profile(&self, user: UserId) -> Result<Profile> {
        Ok(self.lock().stored_mut(user)?.profile.clone())
    }

    async fn update_profile(&self, user: UserId, change: &ProfileUpdate) -> Result<Profile> {
        let mut state = self.lock();
        let taken = change.handle.as_ref().is_some_and(|handle| {
            state
                .accounts
                .iter()
                .any(|a| a.account.user.id != user && a.profile.handle.as_ref() == Some(handle))
        });
        if taken {
            return Err(StoreError::HandleTaken);
        }
        let stored = state.stored_mut(user)?;
        let profile = &mut stored.profile;
        apply(&mut profile.handle, &change.handle);
        apply(&mut profile.first_name, &change.first_name);
        apply(&mut profile.middle_name, &change.middle_name);
        apply(&mut profile.surname, &change.surname);
        apply(&mut profile.birthday, &change.birthday);
        apply(&mut profile.language, &change.language);
        apply(&mut profile.format_locale, &change.format_locale);
        apply(&mut profile.currency, &change.currency);
        apply(&mut profile.first_weekday, &change.first_weekday);
        stored.account.user.name = profile.handle.clone().unwrap_or_default();
        Ok(profile.clone())
    }

    async fn picture(&self, user: UserId) -> Result<Option<Vec<u8>>> {
        Ok(self.lock().stored_mut(user)?.picture.clone())
    }

    async fn set_picture(&self, user: UserId, picture: Option<&[u8]>) -> Result<Profile> {
        let mut state = self.lock();
        let stored = state.stored_mut(user)?;
        if picture.is_some() {
            stored.pictures += 1;
        }
        stored.picture = picture.map(<[u8]>::to_vec);
        stored.profile.picture = picture.map(|_| stored.pictures);
        Ok(stored.profile.clone())
    }

    async fn channels(&self) -> Result<Vec<Channel>> {
        Ok(self.lock().channels.clone())
    }

    async fn insert_message(&self, message: NewMessage) -> Result<Inserted> {
        let mut state = self.lock();
        let key = (message.author.id, message.nonce);
        if let Some(&index) = state.nonces.get(&key) {
            return Ok(Inserted::Duplicate(state.sequenced(index)));
        }
        if !state.channels.iter().any(|c| c.id == message.channel) {
            return Err(StoreError::UnknownChannel);
        }
        let index = state.messages.len();
        state.messages.push(Message {
            id: MessageId(index as u64 + 1),
            channel: message.channel,
            author: message.author,
            text: message.text,
            sent_at_ms: message.sent_at_ms,
            nonce: message.nonce,
        });
        state.nonces.insert(key, index);
        Ok(Inserted::Created(state.sequenced(index)))
    }

    async fn head(&self) -> Result<u64> {
        Ok(self.lock().messages.len() as u64)
    }

    async fn history(
        &self,
        channel: ChannelId,
        before: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<Sequenced>, bool)> {
        let state = self.lock();
        if !state.channels.iter().any(|c| c.id == channel) {
            return Err(StoreError::UnknownChannel);
        }
        // Sequence numbers below `before` sit at indices below `before - 1`.
        let end = before.map_or(state.messages.len(), |b| {
            (b.saturating_sub(1) as usize).min(state.messages.len())
        });
        let mut matching = (0..end)
            .rev()
            .filter(|&i| state.messages[i].channel == channel);
        let mut page: Vec<Sequenced> = matching
            .by_ref()
            .take(limit as usize)
            .map(|i| state.sequenced(i))
            .collect();
        let has_more = matching.next().is_some();
        page.reverse();
        Ok((page, has_more))
    }

    async fn events_after(&self, after: u64, limit: u32) -> Result<Vec<Sequenced>> {
        let state = self.lock();
        let start = (after as usize).min(state.messages.len());
        Ok((start..state.messages.len())
            .take(limit as usize)
            .map(|i| state.sequenced(i))
            .collect())
    }
}
