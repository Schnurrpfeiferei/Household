use async_trait::async_trait;
use protocol::contact::{Contact, ContactFields, ContactsResponse, CreateContact};
use protocol::calendar::{CalendarEntry, CalendarResponse, CreateEntry, UpdateEntry};
use protocol::household::{Household, HouseholdDetails};
use protocol::note::{CreateNote, Note, NotesResponse, UpdateNote};
use protocol::profile::{Profile, ProfileUpdate};
use protocol::rest::{Invite, RegistrationMode};
use protocol::task::{CreateTask, Task, TasksResponse, UpdateTask};
use protocol::{Channel, ChannelId, Sequenced, User, UserId, Uuid};

/// Channels every new database starts with. `migrations/` seeds the same ones.
pub const DEFAULT_CHANNELS: &[&str] = &["general", "random"];

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("unknown channel")]
    UnknownChannel,
    #[error("that email is already registered")]
    EmailTaken,
    #[error("registration needs an invite")]
    RegistrationClosed,
    #[error("that handle is taken")]
    HandleTaken,
    #[error(transparent)]
    Invite(#[from] InviteProblem),
    #[error("no such invite")]
    NoSuchInvite,
    /// Also for a household the caller is not a member of.
    #[error("not found")]
    NoSuchHousehold,
    #[error("not found")]
    NoSuchMember,
    #[error("only an owner of the household may do that")]
    NotOwner,
    #[error("an owner cannot leave while others are members")]
    OwnerMustStay,
    /// Also for a task the caller may not see.
    #[error("not found")]
    NoSuchTask,
    /// Also for a contact the caller may not see.
    #[error("not found")]
    NoSuchContact,
    /// Also for a note the caller may not see, and for one already deleted
    /// when it is to be changed.
    #[error("not found")]
    NoSuchNote,
    /// The task does not recur, or the request asks for it to.
    #[error("the task does not recur")]
    NotRecurring,
    /// Also for an entry the caller may not see, and a deleted one.
    #[error("not found")]
    NoSuchEntry,
    #[error("the assignee is not a member of the household")]
    InvalidAssignee,
    #[error("storage backend: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// Why an invite link does not work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InviteProblem {
    #[error("this invite link is not valid")]
    Unknown,
    #[error("this invite link was already used")]
    Used,
    #[error("this invite link has expired")]
    Expired,
    #[error("this invite link was cancelled")]
    Cancelled,
}

impl InviteProblem {
    /// What is wrong with an invite that exists. Being used outweighs being
    /// cancelled, which outweighs having expired.
    pub(crate) fn of(used: bool, cancelled: bool, expired: bool) -> Option<Self> {
        if used {
            Some(Self::Used)
        } else if cancelled {
            Some(Self::Cancelled)
        } else if expired {
            Some(Self::Expired)
        } else {
            None
        }
    }
}

/// What a working household invite offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The household's name.
    pub household: String,
    /// The public name of whoever created the invite.
    pub invited_by: String,
}

/// A person who can sign in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub user: User,
    pub is_admin: bool,
}

#[derive(Debug, Clone)]
pub struct NewMessage {
    pub channel: ChannelId,
    pub author: User,
    pub text: String,
    pub nonce: Uuid,
    pub sent_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inserted {
    Created(Sequenced),
    /// This author already used this nonce. Holds the original message.
    Duplicate(Sequenced),
}

/// A task as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskChange {
    pub task: Task,
    /// Everyone who can see the task now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing: a create key used again, or
    /// a task already in the state asked for. Nothing is announced then.
    pub changed: bool,
}

/// A contact as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactChange {
    pub contact: Contact,
    /// Everyone who can see the contact now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing. Nothing is announced then.
    pub changed: bool,
}

/// A note as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteChange {
    pub note: Note,
    /// Everyone who can see the note now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing: a create key used again, the
    /// same text again, or a note already deleted. Nothing is announced then.
    pub changed: bool,
}

/// A calendar entry as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryChange {
    pub entry: CalendarEntry,
    /// Everyone who can see the entry.
    pub audience: Vec<UserId>,
    /// `false` when nothing changed: a create key used again, an update that
    /// matches, or a deletion of what is already deleted.
    pub changed: bool,
}

/// Persistence. Sequence numbers are assigned here, starting at 1 with no gaps.
#[async_trait]
pub trait Store: Send + Sync + 'static {
    /// Creates an account with a lower-case `email`. In one atomic step the
    /// first account becomes the admin and may always register; any later one
    /// needs an invite or the registration setting to be `open`.
    ///
    /// With `invite_hash` the invite must work at `now_ms`, whatever the
    /// setting says, and is used up with the account. An invite creates one
    /// account at most, however many registrations run at once, and stays
    /// unused if registering fails.
    async fn register(
        &self,
        email: &str,
        password_hash: &str,
        invite_hash: Option<&str>,
        now_ms: u64,
    ) -> Result<Account>;

    /// Records an invite that works until `expires_at_ms`.
    async fn create_invite(
        &self,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite>;

    /// The invites that work at `now_ms`, newest first.
    async fn open_invites(&self, now_ms: u64) -> Result<Vec<Invite>>;

    /// Fails with [`StoreError::Invite`] if the invite does not work.
    async fn check_invite(&self, token_hash: &str, now_ms: u64) -> Result<()>;

    /// Stops an invite from working. Cancelling it again is not an error; one
    /// that was used gives [`InviteProblem::Used`], an unknown one
    /// [`StoreError::NoSuchInvite`].
    async fn cancel_invite(&self, id: u64, now_ms: u64) -> Result<()>;

    /// The account and password hash for a lower-case email.
    async fn credentials(&self, email: &str) -> Result<Option<(Account, String)>>;

    async fn password_hash(&self, user: UserId) -> Result<Option<String>>;

    /// Stores the new hash and ends every session of the user except
    /// `keep_token_hash`.
    async fn change_password(
        &self,
        user: UserId,
        password_hash: &str,
        keep_token_hash: &str,
    ) -> Result<()>;

    /// Records a session until `expires_at_ms` (Unix time) and forgets expired
    /// ones.
    async fn create_session(
        &self,
        user: UserId,
        token_hash: &str,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<()>;

    /// The account of a session that has not expired at `now_ms`.
    async fn account_for_token(&self, token_hash: &str, now_ms: u64) -> Result<Option<Account>>;

    async fn end_session(&self, token_hash: &str) -> Result<()>;

    async fn registration_mode(&self) -> Result<RegistrationMode>;

    async fn set_registration_mode(&self, mode: RegistrationMode) -> Result<()>;

    async fn profile(&self, user: UserId) -> Result<Profile>;

    /// Applies an already checked change: absent fields stay, empty strings
    /// remove. A handle that someone else has gives
    /// [`StoreError::HandleTaken`] and changes nothing, however many claims run
    /// at once.
    async fn update_profile(&self, user: UserId, change: &ProfileUpdate) -> Result<Profile>;

    /// The profile picture file.
    async fn picture(&self, user: UserId) -> Result<Option<Vec<u8>>>;

    /// Replaces the picture, or removes it with `None`.
    async fn set_picture(&self, user: UserId, picture: Option<&[u8]>) -> Result<Profile>;

    /// Creates a household with `owner` as its first member and owner.
    async fn create_household(
        &self,
        owner: UserId,
        name: &str,
        created_at_ms: u64,
    ) -> Result<Household>;

    /// The households `user` is a member of, in the order they joined them.
    async fn households(&self, user: UserId) -> Result<Vec<Household>>;

    /// A household as `user` sees it, with the invites that work at `now_ms`
    /// if they are an owner. [`StoreError::NoSuchHousehold`] unless they are
    /// a member, as for every method below that takes a user and a household.
    async fn household(
        &self,
        user: UserId,
        household: u64,
        now_ms: u64,
    ) -> Result<HouseholdDetails>;

    /// Removes `member`, who may be `actor` themselves; anyone else only an
    /// owner may remove. In one atomic step, so that however many requests run
    /// at once, a household with members always keeps an owner: the only owner
    /// cannot leave while others remain ([`StoreError::OwnerMustStay`]). A
    /// household that loses its last member is deleted with its invites.
    async fn remove_member(&self, actor: UserId, household: u64, member: UserId) -> Result<()>;

    /// Records an invite into a household. Owners only
    /// ([`StoreError::NotOwner`]).
    async fn create_household_invite(
        &self,
        actor: UserId,
        household: u64,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite>;

    /// Like [`cancel_invite`](Self::cancel_invite), for an invite into this
    /// household. Owners only.
    async fn cancel_household_invite(
        &self,
        actor: UserId,
        household: u64,
        invite: u64,
        now_ms: u64,
    ) -> Result<()>;

    /// What the invite offers; [`StoreError::Invite`] if it does not work.
    async fn household_offer(&self, token_hash: &str, now_ms: u64) -> Result<Offer>;

    /// Makes `user` a member through an invite, which is used up. One invite
    /// admits one person however many accept at once. A member keeps their
    /// membership and leaves the invite unused, and accepting an invite one
    /// has used, while still a member, succeeds again.
    async fn accept_household_invite(
        &self,
        user: UserId,
        token_hash: &str,
        now_ms: u64,
    ) -> Result<Household>;

    /// Creates the task, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the task it made
    /// first, as it is now. A household task needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]) and an assignee to be a member too
    /// ([`StoreError::InvalidAssignee`]); a personal one has no assignee.
    async fn create_task(&self, user: UserId, new: &CreateTask) -> Result<TaskChange>;

    /// Sets whether a task is done. Whoever can see the task may. The last
    /// change to arrive wins: it takes the next version. Setting the state a
    /// task is already in changes nothing. [`StoreError::NoSuchTask`] for a
    /// task `user` cannot see.
    async fn set_task_done(&self, user: UserId, task: u64, done: bool) -> Result<TaskChange>;

    /// Changes the text of a task, and the kind and interval of a recurring
    /// one. [`StoreError::NotRecurring`] when `update` has a repeat and the
    /// task does not recur.
    async fn update_task(&self, user: UserId, task: u64, update: &UpdateTask)
    -> Result<TaskChange>;

    /// Checks a recurring task on `day`, or with `None` takes the last check
    /// back. Checking the day it is already checked on changes nothing.
    async fn check_task(&self, user: UserId, task: u64, day: Option<&str>) -> Result<TaskChange>;

    /// Deletes a task. The task stays as a record with `deleted` set, so that
    /// every device learns of it. Deleting a deleted task changes nothing.
    async fn delete_task(&self, user: UserId, task: u64) -> Result<TaskChange>;

    /// The tasks `user` can see with a version above `since`, lowest version
    /// first, and the highest version assigned.
    async fn tasks_since(&self, user: UserId, since: u64) -> Result<TasksResponse>;

    /// Creates the contact, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the contact it made
    /// first, as it is now. A household contact needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    async fn create_contact(&self, user: UserId, new: &CreateContact) -> Result<ContactChange>;

    /// Replaces the fields of a contact. Whoever can see it may; the last
    /// change to arrive wins. Writing what is already there changes nothing.
    /// [`StoreError::NoSuchContact`] for one `user` cannot see or that was
    /// deleted.
    async fn update_contact(
        &self,
        user: UserId,
        contact: u64,
        fields: &ContactFields,
    ) -> Result<ContactChange>;

    /// Deletes a contact, leaving an empty record. Deleting one that is
    /// already deleted changes nothing. [`StoreError::NoSuchContact`] for one
    /// `user` cannot see.
    async fn delete_contact(&self, user: UserId, contact: u64) -> Result<ContactChange>;

    /// The contacts `user` can see, deleted ones too, with a version above
    /// `since`, lowest version first, and the highest version assigned.
    async fn contacts_since(&self, user: UserId, since: u64) -> Result<ContactsResponse>;

    /// Creates the note, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the note it made
    /// first, as it is now. A household note needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    async fn create_note(&self, user: UserId, new: &CreateNote) -> Result<NoteChange>;

    /// Replaces title and text of a note `user` can see. The last change to
    /// arrive wins. Setting what is already there changes nothing.
    /// [`StoreError::NoSuchNote`] for a note `user` cannot see or that is
    /// deleted.
    async fn update_note(&self, user: UserId, note: u64, to: &UpdateNote) -> Result<NoteChange>;

    /// Deletes a note `user` can see. Deleting a deleted note changes nothing.
    async fn delete_note(&self, user: UserId, note: u64) -> Result<NoteChange>;

    /// The notes `user` can see with a version above `since`, deleted ones
    /// included, lowest version first, and the highest version assigned.
    async fn notes_since(&self, user: UserId, since: u64) -> Result<NotesResponse>;

    /// Creates an entry for `user`; the same `key` again returns the first.
    /// A household entry needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    async fn create_entry(&self, user: UserId, new: &CreateEntry) -> Result<EntryChange>;

    /// Changes title, colour and day, for whoever can see the entry. The last
    /// change to arrive wins. [`StoreError::NoSuchEntry`] for an entry `user`
    /// cannot see, and for a deleted one.
    async fn update_entry(&self, user: UserId, entry: u64, to: &UpdateEntry)
    -> Result<EntryChange>;

    /// Deletes an entry, for whoever can see it. Deleting it again changes
    /// nothing.
    async fn delete_entry(&self, user: UserId, entry: u64) -> Result<EntryChange>;

    /// The entries `user` can see with a version above `since`, deleted ones
    /// included, lowest version first, and the highest version assigned.
    async fn entries_since(&self, user: UserId, since: u64) -> Result<CalendarResponse>;

    async fn channels(&self) -> Result<Vec<Channel>>;

    /// Atomically deduplicates on (author, nonce), assigns the next sequence
    /// number and stores the message.
    async fn insert_message(&self, message: NewMessage) -> Result<Inserted>;

    /// Highest sequence number assigned, or 0.
    async fn head(&self) -> Result<u64>;

    /// The newest `limit` messages of a channel older than `before`, oldest
    /// first, and whether still older ones exist.
    async fn history(
        &self,
        channel: ChannelId,
        before: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<Sequenced>, bool)>;

    /// Up to `limit` messages of any channel with a sequence number above
    /// `after`, oldest first.
    async fn events_after(&self, after: u64, limit: u32) -> Result<Vec<Sequenced>>;
}
