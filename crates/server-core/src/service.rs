use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use protocol::rest::{HistoryQuery, HistoryResponse, LoginResponse};
use protocol::{
    Channel, ChannelId, DEFAULT_PAGE_SIZE, ErrorCode, MAX_MESSAGE_CHARS, MAX_PAGE_SIZE,
    MAX_USERNAME_CHARS, Sequenced, User, UserId, Uuid,
};
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, broadcast};

use crate::{Inserted, NewMessage, RateLimit, RateLimiter, Store, StoreError};

#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Most events replayed on resume. A client further behind must resync.
    pub replay_limit: u32,
    /// Events buffered per connection before a slow one is cut off.
    pub fanout_capacity: usize,
    /// Per-user limit on sends.
    pub send_limit: RateLimit,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            replay_limit: 1000,
            fanout_capacity: 1024,
            send_limit: RateLimit {
                burst: 30,
                per_second: 5.0,
            },
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("unknown or expired session")]
    Unauthorized,
    #[error("user names need 1 to {MAX_USERNAME_CHARS} printable characters")]
    BadUsername,
    #[error("the message is empty")]
    EmptyMessage,
    #[error("the message is longer than {MAX_MESSAGE_CHARS} characters")]
    MessageTooLong,
    #[error("too many messages, slow down")]
    RateLimited,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("internal error")]
    Internal,
}

impl ServiceError {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Unauthorized => ErrorCode::Unauthorized,
            Self::BadUsername => ErrorCode::BadRequest,
            Self::EmptyMessage => ErrorCode::EmptyMessage,
            Self::MessageTooLong => ErrorCode::MessageTooLong,
            Self::RateLimited => ErrorCode::RateLimited,
            Self::Store(StoreError::UnknownChannel) => ErrorCode::UnknownChannel,
            Self::Store(StoreError::Backend(_)) | Self::Internal => ErrorCode::Internal,
        }
    }
}

type Result<T> = std::result::Result<T, ServiceError>;

/// A client's view of the event stream from some point on.
pub struct Subscription {
    /// Newest sequence number at the moment of subscribing.
    pub head: u64,
    /// Events after the requested position up to `head`. `None` means the
    /// position cannot be resumed from and the client must resync.
    pub replay: Option<Vec<Sequenced>>,
    /// Every event after `head`, in order.
    pub live: broadcast::Receiver<Arc<Sequenced>>,
}

struct Inner {
    store: Arc<dyn Store>,
    config: ServiceConfig,
    events: broadcast::Sender<Arc<Sequenced>>,
    /// Highest sequence number broadcast. Holding the lock serialises
    /// publishing, so subscribers see events in order.
    published: Mutex<u64>,
    sends: RateLimiter<UserId>,
}

#[derive(Clone)]
pub struct HouseholdService {
    inner: Arc<Inner>,
}

fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

impl HouseholdService {
    pub async fn new(store: Arc<dyn Store>, config: ServiceConfig) -> Result<Self> {
        let head = store.head().await?;
        let (events, _) = broadcast::channel(config.fanout_capacity);
        Ok(Self {
            inner: Arc::new(Inner {
                sends: RateLimiter::new(config.send_limit),
                store,
                config,
                events,
                published: Mutex::new(head),
            }),
        })
    }

    /// Development sign-in: any valid user name gets a new session.
    pub async fn login(&self, username: &str) -> Result<LoginResponse> {
        let username = username.trim();
        let length = username.chars().count();
        if length == 0 || length > MAX_USERNAME_CHARS || username.chars().any(char::is_control) {
            return Err(ServiceError::BadUsername);
        }
        // Two v4 UUIDs carry 244 random bits.
        let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let user = self
            .inner
            .store
            .create_session(username, &hash(&token))
            .await?;
        Ok(LoginResponse { token, user })
    }

    pub async fn authenticate(&self, token: &str) -> Result<User> {
        self.inner
            .store
            .user_for_token(&hash(token))
            .await?
            .ok_or(ServiceError::Unauthorized)
    }

    pub async fn channels(&self) -> Result<Vec<Channel>> {
        Ok(self.inner.store.channels().await?)
    }

    pub async fn history(
        &self,
        channel: ChannelId,
        query: HistoryQuery,
    ) -> Result<HistoryResponse> {
        let limit = query
            .limit
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE);
        let (messages, has_more) = self
            .inner
            .store
            .history(channel, query.before, limit)
            .await?;
        Ok(HistoryResponse { messages, has_more })
    }

    /// Stores and broadcasts a message, returning its sequence number. Sending
    /// the same nonce again returns the original number and creates nothing.
    pub async fn send(
        &self,
        author: User,
        channel: ChannelId,
        text: String,
        nonce: Uuid,
    ) -> Result<u64> {
        if text.trim().is_empty() {
            return Err(ServiceError::EmptyMessage);
        }
        if text.chars().count() > MAX_MESSAGE_CHARS {
            return Err(ServiceError::MessageTooLong);
        }
        if !self.inner.sends.allow(author.id) {
            return Err(ServiceError::RateLimited);
        }
        let message = NewMessage {
            channel,
            author,
            text,
            nonce,
            sent_at_ms: now_ms(),
        };
        // A separate task, so that a caller that goes away cannot cancel
        // between storing the message and broadcasting it.
        let inner = self.inner.clone();
        tokio::spawn(async move { inner.store_and_publish(message).await })
            .await
            .map_err(|_| ServiceError::Internal)?
    }

    pub async fn subscribe(&self, resume_from: Option<u64>) -> Result<Subscription> {
        // Holding the publish lock makes `head`, the replay and the start of
        // the live stream one consistent cut.
        let published = self.inner.published.lock().await;
        let head = *published;
        let live = self.inner.events.subscribe();
        let limit = self.inner.config.replay_limit;
        let replay = match resume_from {
            Some(from) if from <= head && head - from <= u64::from(limit) => {
                let mut events = self.inner.store.events_after(from, limit).await?;
                events.retain(|e| e.seq <= head);
                Some(events)
            }
            _ => None,
        };
        Ok(Subscription { head, replay, live })
    }

    /// Whether the store answers.
    pub async fn healthy(&self) -> bool {
        self.inner.store.head().await.is_ok()
    }
}

impl Inner {
    async fn store_and_publish(&self, message: NewMessage) -> Result<u64> {
        let mut published = self.published.lock().await;
        let (event, seq) = match self.store.insert_message(message).await? {
            Inserted::Created(event) => {
                let seq = event.seq;
                (Some(event), seq)
            }
            Inserted::Duplicate(original) => (None, original.seq),
        };
        // If an earlier commit succeeded but reported failure, its event was
        // never broadcast. Send anything missing first, to leave no gap.
        while seq > *published + 1 {
            let missed = self
                .store
                .events_after(*published, self.config.replay_limit.max(1))
                .await?;
            if missed.is_empty() {
                break;
            }
            for event in missed.into_iter().filter(|e| e.seq < seq) {
                *published = event.seq;
                self.broadcast(event);
            }
        }
        if seq > *published {
            let event = match event {
                Some(event) => Some(event),
                // A retry of a commit that was never broadcast.
                None => self.store.events_after(seq - 1, 1).await?.pop(),
            };
            if let Some(event) = event {
                *published = seq;
                self.broadcast(event);
            }
        }
        Ok(seq)
    }

    fn broadcast(&self, event: Sequenced) {
        // Fails only when nobody is connected.
        let _ = self.events.send(Arc::new(event));
    }
}
