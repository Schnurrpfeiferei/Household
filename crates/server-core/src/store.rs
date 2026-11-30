use async_trait::async_trait;
use protocol::{Channel, ChannelId, Sequenced, User, Uuid};

/// Channels every new database starts with. `migrations/` seeds the same ones.
pub const DEFAULT_CHANNELS: &[&str] = &["general", "random"];

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("unknown channel")]
    UnknownChannel,
    #[error("storage backend: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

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
    /// Finds or creates the user and records a session for the token hash.
    async fn create_session(&self, username: &str, token_hash: &str) -> Result<User>;

    async fn user_for_token(&self, token_hash: &str) -> Result<Option<User>>;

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
