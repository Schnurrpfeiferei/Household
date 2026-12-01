use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use protocol::contact::{Contact, ContactFields, ContactsResponse, CreateContact};
use protocol::calendar::{CalendarEntry, CalendarResponse, CreateEntry, UpdateEntry};
use protocol::household::{Household, HouseholdDetails, Member, Role};
use protocol::note::{CreateNote, Note, NotesResponse, UpdateNote};
use protocol::profile::{Profile, ProfileUpdate};
use protocol::rest::{Invite, RegistrationMode};
use protocol::task::{CreateTask, Repeat, Task, TaskSpace, TasksResponse, UpdateTask};
use protocol::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId, Uuid};

use crate::store::{
    Account, ContactChange, DEFAULT_CHANNELS, EntryChange, Inserted, InviteProblem, NewMessage,
    NoteChange, Offer, Result, Store, StoreError, TaskChange,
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
    households: HashMap<u64, StoredHousehold>,
    /// Households ever created, so that an id is never reused.
    households_created: u64,
    /// Index `i` holds the household invite with id `i + 1`. Those of a
    /// deleted household stay, out of reach.
    household_invites: Vec<StoredHouseholdInvite>,
    channels: Vec<Channel>,
    /// Index `i` holds sequence number `i + 1`.
    messages: Vec<Message>,
    nonces: HashMap<(UserId, Uuid), usize>,
    /// Every task, in the order they were created; the id is the index plus 1.
    tasks: Vec<StoredTask>,
    task_keys: HashMap<(UserId, Uuid), usize>,
    /// Highest task version assigned.
    task_head: u64,
    /// Every contact, in the order they were created; the id is the index plus 1.
    contacts: Vec<StoredContact>,
    contact_keys: HashMap<(UserId, Uuid), usize>,
    contact_head: u64,
    /// Every note, in the order they were created; the id is the index plus 1.
    notes: Vec<StoredNote>,
    note_keys: HashMap<(UserId, Uuid), usize>,
    /// Highest note version assigned.
    note_head: u64,
    /// Every calendar entry; the id is the index plus 1.
    entries: Vec<CalendarEntry>,
    entry_keys: HashMap<(UserId, Uuid), usize>,
    entry_head: u64,
}

struct StoredContact {
    owner: UserId,
    contact: Contact,
}

struct StoredNote {
    owner: UserId,
    note: Note,
}

struct StoredTask {
    owner: UserId,
    task: Task,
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

struct StoredHousehold {
    name: String,
    /// In the order they joined, each with whether they are an owner.
    members: Vec<(UserId, bool)>,
}

struct StoredHouseholdInvite {
    household: u64,
    created_by: UserId,
    used_by: Option<UserId>,
    invite: StoredInvite,
}

fn role(is_owner: bool) -> Role {
    if is_owner { Role::Owner } else { Role::Member }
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

    /// Whether `user` can see the task at this index.
    fn can_see_task(&self, user: UserId, index: usize) -> bool {
        let stored = &self.tasks[index];
        match stored.task.space {
            TaskSpace::Personal => stored.owner == user,
            TaskSpace::Household(id) => self.membership(user, id).is_ok(),
        }
    }

    /// The index of a task `user` can see.
    fn visible_task(&self, user: UserId, task: u64) -> Result<usize> {
        usize::try_from(task)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| self.tasks.get(i).is_some() && self.can_see_task(user, i))
            .ok_or(StoreError::NoSuchTask)
    }

    /// Like [`Self::visible_task`], and a deleted task is not there.
    fn live_task(&self, user: UserId, task: u64) -> Result<usize> {
        let index = self.visible_task(user, task)?;
        if self.tasks[index].task.deleted {
            return Err(StoreError::NoSuchTask);
        }
        Ok(index)
    }

    /// Stores `next` in place of the task at `index` if it differs, with the
    /// next version.
    fn replace_task(&mut self, index: usize, mut next: Task) -> TaskChange {
        let changed = Task {
            version: self.tasks[index].task.version,
            ..next.clone()
        } != self.tasks[index].task;
        if changed {
            self.task_head += 1;
            next.version = self.task_head;
            self.tasks[index].task = next;
        }
        TaskChange {
            task: self.tasks[index].task.clone(),
            audience: self.task_audience(index),
            changed,
        }
    }

    /// Everyone who can see the task at this index.
    fn task_audience(&self, index: usize) -> Vec<UserId> {
        let stored = &self.tasks[index];
        match stored.task.space {
            TaskSpace::Personal => vec![stored.owner],
            TaskSpace::Household(id) => self
                .households
                .get(&id)
                .map(|h| h.members.iter().map(|(m, _)| *m).collect())
                .unwrap_or_default(),
        }
    }

    fn can_see_contact(&self, user: UserId, index: usize) -> bool {
        let stored = &self.contacts[index];
        match stored.contact.space {
            TaskSpace::Personal => stored.owner == user,
            TaskSpace::Household(id) => self.membership(user, id).is_ok(),
        }
    }

    fn contact_audience(&self, index: usize) -> Vec<UserId> {
        let stored = &self.contacts[index];
        match stored.contact.space {
            TaskSpace::Personal => vec![stored.owner],
            TaskSpace::Household(id) => self
                .households
                .get(&id)
                .map(|h| h.members.iter().map(|(m, _)| *m).collect())
                .unwrap_or_default(),
        }
    }

    /// The index of a contact `user` can see.
    fn visible_contact(&self, user: UserId, id: u64) -> Result<usize> {
        usize::try_from(id)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| self.contacts.get(i).is_some() && self.can_see_contact(user, i))
            .ok_or(StoreError::NoSuchContact)
    }

    fn contact_change(&self, index: usize, changed: bool) -> ContactChange {
        ContactChange {
            contact: self.contacts[index].contact.clone(),
            audience: self.contact_audience(index),
            changed,
        }
    }

    fn can_see_note(&self, user: UserId, index: usize) -> bool {
        let stored = &self.notes[index];
        match stored.note.space {
            TaskSpace::Personal => stored.owner == user,
            TaskSpace::Household(id) => self.membership(user, id).is_ok(),
        }
    }

    fn note_audience(&self, index: usize) -> Vec<UserId> {
        let stored = &self.notes[index];
        match stored.note.space {
            TaskSpace::Personal => vec![stored.owner],
            TaskSpace::Household(id) => self
                .households
                .get(&id)
                .map(|h| h.members.iter().map(|(m, _)| *m).collect())
                .unwrap_or_default(),
        }
    }

    /// The index of a note `user` can see.
    fn visible_note(&self, user: UserId, id: u64) -> Result<usize> {
        usize::try_from(id)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| self.notes.get(i).is_some() && self.can_see_note(user, i))
            .ok_or(StoreError::NoSuchNote)
    }

    fn note_change(&self, index: usize, changed: bool) -> NoteChange {
        NoteChange {
            note: self.notes[index].note.clone(),
            audience: self.note_audience(index),
            changed,
        }
    }

    fn can_see_entry(&self, user: UserId, index: usize) -> bool {
        let entry = &self.entries[index];
        match entry.space {
            TaskSpace::Personal => entry.owner == user,
            TaskSpace::Household(id) => self.membership(user, id).is_ok(),
        }
    }

    fn entry_audience(&self, index: usize) -> Vec<UserId> {
        let entry = &self.entries[index];
        match entry.space {
            TaskSpace::Personal => vec![entry.owner],
            TaskSpace::Household(id) => self
                .households
                .get(&id)
                .map(|h| h.members.iter().map(|(m, _)| *m).collect())
                .unwrap_or_default(),
        }
    }

    /// The index of a live entry `user` can see.
    fn visible_entry(&self, user: UserId, id: u64) -> Result<usize> {
        usize::try_from(id)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| {
                self.entries.get(i).is_some_and(|e| !e.deleted) && self.can_see_entry(user, i)
            })
            .ok_or(StoreError::NoSuchEntry)
    }

    fn entry_change(&self, index: usize, changed: bool) -> EntryChange {
        EntryChange {
            entry: self.entries[index].clone(),
            audience: self.entry_audience(index),
            changed,
        }
    }

    /// A household and whether `user` owns it, if they are a member.
    fn membership(&self, user: UserId, household: u64) -> Result<(&StoredHousehold, bool)> {
        let found = self
            .households
            .get(&household)
            .ok_or(StoreError::NoSuchHousehold)?;
        let (_, is_owner) = found
            .members
            .iter()
            .find(|(member, _)| *member == user)
            .ok_or(StoreError::NoSuchHousehold)?;
        Ok((found, *is_owner))
    }

    fn require_owner(&self, user: UserId, household: u64) -> Result<()> {
        match self.membership(user, household)? {
            (_, true) => Ok(()),
            (_, false) => Err(StoreError::NotOwner),
        }
    }

    fn as_seen_by(&self, user: UserId, household: u64) -> Result<Household> {
        let (found, is_owner) = self.membership(user, household)?;
        let members = found
            .members
            .iter()
            .map(|&(id, is_owner)| Member {
                id,
                name: self.public_name(id),
                role: role(is_owner),
            })
            .collect();
        Ok(Household {
            id: household,
            name: found.name.clone(),
            role: role(is_owner),
            members,
        })
    }

    fn public_name(&self, user: UserId) -> String {
        self.accounts
            .iter()
            .find(|a| a.account.user.id == user)
            .map(|a| a.account.user.name.clone())
            .unwrap_or_default()
    }

    /// The position of the household invite with this token. One whose
    /// household is gone is unknown, as it is in Postgres.
    fn household_invite(&self, token_hash: &str) -> Result<usize> {
        let found = self.household_invites.iter().position(|i| {
            i.invite.token_hash == token_hash && self.households.contains_key(&i.household)
        });
        Ok(found.ok_or(InviteProblem::Unknown)?)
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

    async fn create_household(
        &self,
        owner: UserId,
        name: &str,
        _created_at_ms: u64,
    ) -> Result<Household> {
        let mut state = self.lock();
        state.households_created += 1;
        let id = state.households_created;
        let stored = StoredHousehold {
            name: name.to_owned(),
            members: vec![(owner, true)],
        };
        state.households.insert(id, stored);
        state.as_seen_by(owner, id)
    }

    async fn households(&self, user: UserId) -> Result<Vec<Household>> {
        let state = self.lock();
        // Households in the order they were created stand in for the order of
        // joining, which Postgres keeps.
        let mut ids: Vec<u64> = state.households.keys().copied().collect();
        ids.sort_unstable();
        Ok(ids
            .into_iter()
            .filter_map(|id| state.as_seen_by(user, id).ok())
            .collect())
    }

    async fn household(
        &self,
        user: UserId,
        household: u64,
        now_ms: u64,
    ) -> Result<HouseholdDetails> {
        let state = self.lock();
        let seen = state.as_seen_by(user, household)?;
        let (found, is_owner) = state.membership(user, household)?;
        let members = found
            .members
            .iter()
            .map(|&(id, is_owner)| Member {
                id,
                name: state.public_name(id),
                role: role(is_owner),
            })
            .collect();
        let invites = state
            .household_invites
            .iter()
            .rev()
            .filter(|i| is_owner && i.household == household)
            .filter(|i| i.invite.problem(now_ms).is_none())
            .map(|i| i.invite.invite.clone())
            .collect();
        Ok(HouseholdDetails {
            household: seen,
            members,
            invites,
        })
    }

    async fn remove_member(&self, actor: UserId, household: u64, member: UserId) -> Result<()> {
        let mut state = self.lock();
        let (found, is_owner) = state.membership(actor, household)?;
        if member != actor && !is_owner {
            return Err(StoreError::NotOwner);
        }
        if !found.members.iter().any(|(id, _)| *id == member) {
            return Err(StoreError::NoSuchMember);
        }
        let rest: Vec<(UserId, bool)> = found
            .members
            .iter()
            .copied()
            .filter(|(id, _)| *id != member)
            .collect();
        if !rest.is_empty() && !rest.iter().any(|(_, owner)| *owner) {
            return Err(StoreError::OwnerMustStay);
        }
        if rest.is_empty() {
            state.households.remove(&household);
        } else if let Some(stored) = state.households.get_mut(&household) {
            stored.members = rest;
        }
        Ok(())
    }

    async fn create_household_invite(
        &self,
        actor: UserId,
        household: u64,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite> {
        let mut state = self.lock();
        state.require_owner(actor, household)?;
        let invite = Invite {
            id: state.household_invites.len() as u64 + 1,
            created_at_ms,
            expires_at_ms,
        };
        state.household_invites.push(StoredHouseholdInvite {
            household,
            created_by: actor,
            used_by: None,
            invite: StoredInvite {
                token_hash: token_hash.to_owned(),
                invite: invite.clone(),
                used: false,
                cancelled: false,
            },
        });
        Ok(invite)
    }

    async fn cancel_household_invite(
        &self,
        actor: UserId,
        household: u64,
        invite: u64,
        _now_ms: u64,
    ) -> Result<()> {
        let mut state = self.lock();
        state.require_owner(actor, household)?;
        let found = state
            .household_invites
            .iter_mut()
            .find(|i| i.household == household && i.invite.invite.id == invite)
            .ok_or(StoreError::NoSuchInvite)?;
        if found.invite.used {
            return Err(InviteProblem::Used.into());
        }
        found.invite.cancelled = true;
        Ok(())
    }

    async fn household_offer(&self, token_hash: &str, now_ms: u64) -> Result<Offer> {
        let state = self.lock();
        let found = &state.household_invites[state.household_invite(token_hash)?];
        if let Some(problem) = found.invite.problem(now_ms) {
            return Err(problem.into());
        }
        let household = state
            .households
            .get(&found.household)
            .ok_or(InviteProblem::Unknown)?;
        Ok(Offer {
            household: household.name.clone(),
            invited_by: state.public_name(found.created_by),
        })
    }

    async fn accept_household_invite(
        &self,
        user: UserId,
        token_hash: &str,
        now_ms: u64,
    ) -> Result<Household> {
        let mut state = self.lock();
        let index = state.household_invite(token_hash)?;
        let found = &state.household_invites[index];
        let household = found.household;
        let used_by_them = found.used_by == Some(user);
        let problem = found.invite.problem(now_ms);
        let member = state.as_seen_by(user, household).ok();
        if let Some(seen) = &member
            && used_by_them
        {
            return Ok(seen.clone());
        }
        if let Some(problem) = problem {
            return Err(problem.into());
        }
        if let Some(seen) = member {
            return Ok(seen);
        }
        state
            .households
            .get_mut(&household)
            .ok_or(InviteProblem::Unknown)?
            .members
            .push((user, false));
        let invite = &mut state.household_invites[index];
        invite.used_by = Some(user);
        invite.invite.used = true;
        state.as_seen_by(user, household)
    }

    async fn create_task(&self, user: UserId, new: &CreateTask) -> Result<TaskChange> {
        let mut state = self.lock();
        if let Some(&index) = state.task_keys.get(&(user, new.key)) {
            let audience = state.task_audience(index);
            let task = state.tasks[index].task.clone();
            return Ok(TaskChange {
                task,
                audience,
                changed: false,
            });
        }
        match new.space {
            TaskSpace::Personal => {
                if new.assignee.is_some() {
                    return Err(StoreError::InvalidAssignee);
                }
            }
            TaskSpace::Household(id) => {
                let (household, _) = state.membership(user, id)?;
                if let Some(assignee) = new.assignee
                    && !household.members.iter().any(|(m, _)| *m == assignee)
                {
                    return Err(StoreError::InvalidAssignee);
                }
            }
        }
        state.task_head += 1;
        let task = Task {
            id: state.tasks.len() as u64 + 1,
            space: new.space,
            title: new.title.clone(),
            note: new.note.clone(),
            due: new.due.clone(),
            assignee: new.assignee,
            done: false,
            repeat: new.repeat.map(|r| Repeat {
                kind: r.kind,
                every_days: r.every_days,
                checked: None,
                previous: None,
            }),
            deleted: false,
            version: state.task_head,
        };
        let index = state.tasks.len();
        state.tasks.push(StoredTask {
            owner: user,
            task: task.clone(),
        });
        state.task_keys.insert((user, new.key), index);
        Ok(TaskChange {
            task,
            audience: state.task_audience(index),
            changed: true,
        })
    }

    async fn set_task_done(&self, user: UserId, task: u64, done: bool) -> Result<TaskChange> {
        let mut state = self.lock();
        let index = usize::try_from(task)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| state.tasks.get(i).is_some() && state.can_see_task(user, i))
            .ok_or(StoreError::NoSuchTask)?;
        let changed = state.tasks[index].task.done != done;
        if changed {
            state.task_head += 1;
            let version = state.task_head;
            let stored = &mut state.tasks[index].task;
            stored.done = done;
            stored.version = version;
        }
        Ok(TaskChange {
            task: state.tasks[index].task.clone(),
            audience: state.task_audience(index),
            changed,
        })
    }

    async fn update_task(
        &self,
        user: UserId,
        task: u64,
        update: &UpdateTask,
    ) -> Result<TaskChange> {
        let mut state = self.lock();
        let index = state.live_task(user, task)?;
        if update.repeat.is_some() && state.tasks[index].task.repeat.is_none() {
            return Err(StoreError::NotRecurring);
        }
        let mut next = state.tasks[index].task.clone();
        next.title = update.title.clone();
        next.note = update.note.clone();
        if let (Some(new), Some(repeat)) = (update.repeat, next.repeat.as_mut()) {
            repeat.kind = new.kind;
            repeat.every_days = new.every_days;
        }
        Ok(state.replace_task(index, next))
    }

    async fn check_task(&self, user: UserId, task: u64, day: Option<&str>) -> Result<TaskChange> {
        let mut state = self.lock();
        let index = state.live_task(user, task)?;
        let mut next = state.tasks[index].task.clone();
        let repeat = next.repeat.as_mut().ok_or(StoreError::NotRecurring)?;
        match day {
            Some(day) if repeat.checked.as_deref() != Some(day) => {
                repeat.previous = repeat.checked.take();
                repeat.checked = Some(day.to_owned());
            }
            Some(_) => {}
            None => {
                repeat.checked = repeat.previous.take();
            }
        }
        Ok(state.replace_task(index, next))
    }

    async fn delete_task(&self, user: UserId, task: u64) -> Result<TaskChange> {
        let mut state = self.lock();
        let index = state.visible_task(user, task)?;
        let mut next = state.tasks[index].task.clone();
        next.deleted = true;
        Ok(state.replace_task(index, next))
    }

    async fn tasks_since(&self, user: UserId, since: u64) -> Result<TasksResponse> {
        let state = self.lock();
        let mut tasks: Vec<Task> = (0..state.tasks.len())
            .filter(|&i| state.can_see_task(user, i))
            .map(|i| state.tasks[i].task.clone())
            .filter(|t| t.version > since)
            .collect();
        tasks.sort_by_key(|t| t.version);
        Ok(TasksResponse {
            tasks,
            head: state.task_head,
        })
    }

    async fn create_contact(&self, user: UserId, new: &CreateContact) -> Result<ContactChange> {
        let mut state = self.lock();
        if let Some(&index) = state.contact_keys.get(&(user, new.key)) {
            return Ok(state.contact_change(index, false));
        }
        if let TaskSpace::Household(id) = new.space {
            state.membership(user, id)?;
        }
        state.contact_head += 1;
        let index = state.contacts.len();
        let contact = Contact {
            id: index as u64 + 1,
            space: new.space,
            fields: new.fields.clone(),
            deleted: false,
            version: state.contact_head,
        };
        state.contacts.push(StoredContact {
            owner: user,
            contact,
        });
        state.contact_keys.insert((user, new.key), index);
        Ok(state.contact_change(index, true))
    }

    async fn update_contact(
        &self,
        user: UserId,
        contact: u64,
        fields: &ContactFields,
    ) -> Result<ContactChange> {
        let mut state = self.lock();
        let index = state.visible_contact(user, contact)?;
        if state.contacts[index].contact.deleted {
            return Err(StoreError::NoSuchContact);
        }
        let changed = state.contacts[index].contact.fields != *fields;
        if changed {
            state.contact_head += 1;
            let version = state.contact_head;
            let stored = &mut state.contacts[index].contact;
            stored.fields = fields.clone();
            stored.version = version;
        }
        Ok(state.contact_change(index, changed))
    }

    async fn delete_contact(&self, user: UserId, contact: u64) -> Result<ContactChange> {
        let mut state = self.lock();
        let index = state.visible_contact(user, contact)?;
        let changed = !state.contacts[index].contact.deleted;
        if changed {
            state.contact_head += 1;
            let version = state.contact_head;
            let stored = &mut state.contacts[index].contact;
            stored.fields = ContactFields::default();
            stored.deleted = true;
            stored.version = version;
        }
        Ok(state.contact_change(index, changed))
    }

    async fn contacts_since(&self, user: UserId, since: u64) -> Result<ContactsResponse> {
        let state = self.lock();
        let mut contacts: Vec<Contact> = (0..state.contacts.len())
            .filter(|&i| state.can_see_contact(user, i))
            .map(|i| state.contacts[i].contact.clone())
            .filter(|c| c.version > since)
            .collect();
        contacts.sort_by_key(|c| c.version);
        Ok(ContactsResponse {
            contacts,
            head: state.contact_head,
        })
    }

    async fn create_note(&self, user: UserId, new: &CreateNote) -> Result<NoteChange> {
        let mut state = self.lock();
        if let Some(&index) = state.note_keys.get(&(user, new.key)) {
            return Ok(state.note_change(index, false));
        }
        if let TaskSpace::Household(id) = new.space {
            state.membership(user, id)?;
        }
        state.note_head += 1;
        let index = state.notes.len();
        let note = Note {
            id: index as u64 + 1,
            space: new.space,
            title: new.title.clone(),
            text: new.text.clone(),
            created: new.created,
            deleted: false,
            version: state.note_head,
        };
        state.notes.push(StoredNote { owner: user, note });
        state.note_keys.insert((user, new.key), index);
        Ok(state.note_change(index, true))
    }

    async fn update_note(&self, user: UserId, note: u64, to: &UpdateNote) -> Result<NoteChange> {
        let mut state = self.lock();
        let index = state.visible_note(user, note)?;
        let current = &state.notes[index].note;
        if current.deleted {
            return Err(StoreError::NoSuchNote);
        }
        let changed = current.title != to.title || current.text != to.text;
        if changed {
            state.note_head += 1;
            let version = state.note_head;
            let stored = &mut state.notes[index].note;
            stored.title = to.title.clone();
            stored.text = to.text.clone();
            stored.version = version;
        }
        Ok(state.note_change(index, changed))
    }

    async fn delete_note(&self, user: UserId, note: u64) -> Result<NoteChange> {
        let mut state = self.lock();
        let index = state.visible_note(user, note)?;
        let changed = !state.notes[index].note.deleted;
        if changed {
            state.note_head += 1;
            let version = state.note_head;
            let stored = &mut state.notes[index].note;
            stored.title = None;
            stored.text = None;
            stored.deleted = true;
            stored.version = version;
        }
        Ok(state.note_change(index, changed))
    }

    async fn notes_since(&self, user: UserId, since: u64) -> Result<NotesResponse> {
        let state = self.lock();
        let mut notes: Vec<Note> = (0..state.notes.len())
            .filter(|&i| state.can_see_note(user, i))
            .map(|i| state.notes[i].note.clone())
            .filter(|n| n.version > since)
            .collect();
        notes.sort_by_key(|n| n.version);
        Ok(NotesResponse {
            notes,
            head: state.note_head,
        })
    }

    async fn create_entry(&self, user: UserId, new: &CreateEntry) -> Result<EntryChange> {
        let mut state = self.lock();
        if let Some(&index) = state.entry_keys.get(&(user, new.key)) {
            return Ok(state.entry_change(index, false));
        }
        if let TaskSpace::Household(id) = new.space {
            state.membership(user, id)?;
        }
        state.entry_head += 1;
        let index = state.entries.len();
        let entry = CalendarEntry {
            id: index as u64 + 1,
            space: new.space,
            owner: user,
            title: new.title.clone(),
            color: new.color.clone(),
            day: new.day.clone(),
            deleted: false,
            version: state.entry_head,
        };
        state.entries.push(entry);
        state.entry_keys.insert((user, new.key), index);
        Ok(state.entry_change(index, true))
    }

    async fn update_entry(
        &self,
        user: UserId,
        entry: u64,
        to: &UpdateEntry,
    ) -> Result<EntryChange> {
        let mut state = self.lock();
        let index = state.visible_entry(user, entry)?;
        let found = &state.entries[index];
        let changed = (&found.title, &found.color, &found.day) != (&to.title, &to.color, &to.day);
        if changed {
            state.entry_head += 1;
            let version = state.entry_head;
            let found = &mut state.entries[index];
            found.title.clone_from(&to.title);
            found.color.clone_from(&to.color);
            found.day.clone_from(&to.day);
            found.version = version;
        }
        Ok(state.entry_change(index, changed))
    }

    async fn delete_entry(&self, user: UserId, entry: u64) -> Result<EntryChange> {
        let mut state = self.lock();
        let index = usize::try_from(entry)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .filter(|&i| state.entries.get(i).is_some() && state.can_see_entry(user, i))
            .ok_or(StoreError::NoSuchEntry)?;
        let changed = !state.entries[index].deleted;
        if changed {
            state.entry_head += 1;
            let version = state.entry_head;
            let found = &mut state.entries[index];
            found.deleted = true;
            // A tombstone keeps nothing of what the entry said.
            found.title.clear();
            found.version = version;
        }
        Ok(state.entry_change(index, changed))
    }

    async fn entries_since(&self, user: UserId, since: u64) -> Result<CalendarResponse> {
        let state = self.lock();
        let mut entries: Vec<CalendarEntry> = (0..state.entries.len())
            .filter(|&i| state.can_see_entry(user, i))
            .map(|i| state.entries[i].clone())
            .filter(|e| e.version > since)
            .collect();
        entries.sort_by_key(|e| e.version);
        Ok(CalendarResponse {
            entries,
            head: state.entry_head,
        })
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
