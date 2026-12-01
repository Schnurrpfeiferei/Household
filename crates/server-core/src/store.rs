use async_trait::async_trait;
use protocol::profile::{Profile, ProfileUpdate};
use protocol::rest::RegistrationMode;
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
    #[error("storage backend: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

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

/// Persistence. Sequence numbers are assigned here, starting at 1 with no gaps.
#[async_trait]
pub trait Store: Send + Sync + 'static {
    /// Creates an account with a lower-case `email`. In one atomic step the
    /// first account becomes the admin and may always register; any later one
    /// needs the registration setting to be `open`.
    async fn register(&self, email: &str, password_hash: &str) -> Result<Account>;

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
