use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use protocol::contact::Contact;
use protocol::note::{MAX_NOTE_TEXT_CHARS, Note};
use protocol::profile::{Picture, Profile, ProfileUpdate};
use protocol::rest::{
    CreatedInvite, DEFAULT_INVITE_DAYS, HistoryQuery, HistoryResponse, InvitesResponse,
    LoginResponse, MAX_INVITE_DAYS, ServerSettings,
};
use protocol::task::{MAX_TASK_NOTE_CHARS, Task};
use protocol::{
    Channel, ChannelId, DEFAULT_PAGE_SIZE, ErrorCode, MAX_EMAIL_CHARS, MAX_MESSAGE_CHARS,
    MAX_PAGE_SIZE, MAX_PASSWORD_CHARS, MIN_PASSWORD_CHARS, Sequenced, User, UserId, Uuid,
};
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, broadcast};

use crate::profile;
use crate::{
    Account, Inserted, InviteProblem, NewMessage, RateLimit, RateLimiter, Store, StoreError,
};

#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Most events replayed on resume. A client further behind must resync.
    pub replay_limit: u32,
    /// Events buffered per connection before a slow one is cut off.
    pub fanout_capacity: usize,
    /// Per-user limit on sends.
    pub send_limit: RateLimit,
    /// Per-email limit on sign-in attempts, whatever address they come from.
    pub login_limit: RateLimit,
    /// How long a session lasts.
    pub session_ttl: Duration,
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
            login_limit: RateLimit {
                burst: 10,
                per_second: 0.1,
            },
            session_ttl: Duration::from_secs(30 * 24 * 3600),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("unknown or expired session")]
    Unauthorized,
    #[error("wrong email or password")]
    InvalidCredentials,
    #[error("registration needs an invite")]
    RegistrationClosed,
    #[error("that email is already registered")]
    EmailTaken,
    #[error("that is not an email address")]
    InvalidEmail,
    #[error("passwords need {MIN_PASSWORD_CHARS} to {MAX_PASSWORD_CHARS} characters")]
    WeakPassword,
    #[error("not found")]
    NotFound,
    #[error("a handle has 3 to 30 letters a to z, digits and underscores")]
    InvalidHandle,
    #[error("that name is empty or too long")]
    InvalidName,
    #[error("that is not a birthday")]
    InvalidBirthday,
    #[error("a birthday cannot be in the future")]
    BirthdayInFuture,
    #[error("that language or region setting cannot be used")]
    InvalidSetting,
    #[error("the picture is too large")]
    PictureTooLarge,
    #[error("that file is not a JPEG, PNG or WebP picture")]
    NotAnImage,
    #[error("the request could not be read")]
    BadRequest,
    #[error("the task note is longer than {MAX_TASK_NOTE_CHARS} characters")]
    NoteTooLong,
    #[error("the contact needs a name of 1 to 200 characters")]
    InvalidContactName,
    #[error("that is not an email address")]
    InvalidContactEmail,
    #[error("that is not a phone number")]
    InvalidContactPhone,
    #[error("a contact's role, phone number or note is too long")]
    ContactFieldTooLong,
    #[error("the note has neither a title nor text")]
    NoteEmpty,
    #[error("the note text is longer than {MAX_NOTE_TEXT_CHARS} characters")]
    NoteTextTooLong,
    #[error("that is not one of the colours")]
    InvalidColor,
    #[error("that is not a day")]
    InvalidDueDay,
    #[error("a recurring task repeats every 1 to 365 days, and has no due day or assignee")]
    InvalidInterval,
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
            Self::InvalidCredentials => ErrorCode::InvalidCredentials,
            Self::RegistrationClosed | Self::Store(StoreError::RegistrationClosed) => {
                ErrorCode::RegistrationClosed
            }
            Self::EmailTaken | Self::Store(StoreError::EmailTaken) => ErrorCode::EmailTaken,
            Self::InvalidEmail => ErrorCode::InvalidEmail,
            Self::WeakPassword => ErrorCode::WeakPassword,
            Self::NotFound
            | Self::Store(
                StoreError::NoSuchInvite | StoreError::NoSuchHousehold | StoreError::NoSuchMember,
            ) => ErrorCode::NotFound,
            Self::Store(StoreError::NotOwner) => ErrorCode::NotOwner,
            Self::Store(StoreError::OwnerMustStay) => ErrorCode::OwnerMustStay,
            Self::Store(StoreError::NoSuchTask) => ErrorCode::NotFound,
            Self::Store(StoreError::InvalidAssignee) => ErrorCode::InvalidAssignee,
            Self::Store(StoreError::NoSuchContact) => ErrorCode::NotFound,
            Self::InvalidContactName => ErrorCode::InvalidName,
            Self::InvalidContactEmail => ErrorCode::InvalidContactEmail,
            Self::InvalidContactPhone => ErrorCode::InvalidContactPhone,
            Self::ContactFieldTooLong => ErrorCode::ContactFieldTooLong,
            Self::Store(StoreError::NoSuchNote) => ErrorCode::NotFound,
            Self::NoteEmpty => ErrorCode::NoteEmpty,
            Self::NoteTextTooLong => ErrorCode::NoteTextTooLong,
            Self::NoteTooLong => ErrorCode::NoteTooLong,
            Self::InvalidDueDay => ErrorCode::InvalidDueDay,
            Self::InvalidInterval | Self::Store(StoreError::NotRecurring) => {
                ErrorCode::InvalidInterval
            }
            Self::InvalidColor => ErrorCode::InvalidColor,
            Self::Store(StoreError::NoSuchEntry) => ErrorCode::NotFound,
            Self::Store(StoreError::Invite(problem)) => match problem {
                InviteProblem::Unknown => ErrorCode::InviteUnknown,
                InviteProblem::Used => ErrorCode::InviteUsed,
                InviteProblem::Expired => ErrorCode::InviteExpired,
                InviteProblem::Cancelled => ErrorCode::InviteCancelled,
            },
            Self::Store(StoreError::HandleTaken) => ErrorCode::HandleTaken,
            Self::InvalidHandle => ErrorCode::InvalidHandle,
            Self::InvalidName => ErrorCode::InvalidName,
            Self::InvalidBirthday => ErrorCode::InvalidBirthday,
            Self::BirthdayInFuture => ErrorCode::BirthdayInFuture,
            Self::InvalidSetting => ErrorCode::InvalidSetting,
            Self::PictureTooLarge => ErrorCode::PictureTooLarge,
            Self::NotAnImage => ErrorCode::NotAnImage,
            Self::BadRequest => ErrorCode::BadRequest,
            Self::EmptyMessage => ErrorCode::EmptyMessage,
            Self::MessageTooLong => ErrorCode::MessageTooLong,
            Self::RateLimited => ErrorCode::RateLimited,
            Self::Store(StoreError::UnknownChannel) => ErrorCode::UnknownChannel,
            Self::Store(StoreError::Backend(_)) | Self::Internal => ErrorCode::Internal,
        }
    }
}

const DAY_MS: u64 = 24 * 3600 * 1000;

type Result<T> = std::result::Result<T, ServiceError>;

mod contact;
mod calendar;
mod household;
mod note;
mod task;

/// When an invite created at `now` and meant to work for `valid_days` stops
/// working.
fn expiry(valid_days: Option<u32>, now: u64) -> Result<u64> {
    let days = valid_days.unwrap_or(DEFAULT_INVITE_DAYS);
    if !(1..=MAX_INVITE_DAYS).contains(&days) {
        return Err(ServiceError::InvalidSetting);
    }
    Ok(now.saturating_add(u64::from(days) * DAY_MS))
}

/// A client's view of the event stream from some point on.
pub struct Subscription {
    /// Newest sequence number at the moment of subscribing.
    pub head: u64,
    /// Events after the requested position up to `head`. `None` means the
    /// position cannot be resumed from and the client must resync.
    pub replay: Option<Vec<Sequenced>>,
    /// Every event after `head`, in order.
    pub live: broadcast::Receiver<Arc<Sequenced>>,
    /// Every task change after subscribing, for whoever is in its audience.
    pub tasks: broadcast::Receiver<Arc<TaskEvent>>,
    /// Every contact change after subscribing, for whoever is in its audience.
    pub contacts: broadcast::Receiver<Arc<ContactEvent>>,
    /// Every note change after subscribing, for whoever is in its audience.
    pub notes: broadcast::Receiver<Arc<NoteEvent>>,
    /// Every calendar change after subscribing.
    pub entries: broadcast::Receiver<Arc<EntryEvent>>,
}

/// A note change and who is to hear of it.
#[derive(Debug)]
pub struct NoteEvent {
    pub note: Note,
    pub audience: Vec<UserId>,
}

/// A task change and who is to hear of it.
#[derive(Debug)]
pub struct TaskEvent {
    pub task: Task,
    pub audience: Vec<UserId>,
}

/// A contact change and who is to hear of it.
#[derive(Debug)]
pub struct ContactEvent {
    pub contact: Contact,
    pub audience: Vec<UserId>,
}

/// A calendar change and who is to hear of it.
#[derive(Debug)]
pub struct EntryEvent {
    pub entry: protocol::calendar::CalendarEntry,
    pub audience: Vec<UserId>,
}

struct Inner {
    store: Arc<dyn Store>,
    config: ServiceConfig,
    events: broadcast::Sender<Arc<Sequenced>>,
    task_events: broadcast::Sender<Arc<TaskEvent>>,
    contact_events: broadcast::Sender<Arc<ContactEvent>>,
    note_events: broadcast::Sender<Arc<NoteEvent>>,
    entry_events: broadcast::Sender<Arc<EntryEvent>>,
    /// Highest sequence number broadcast. Holding the lock serialises
    /// publishing, so subscribers see events in order.
    published: Mutex<u64>,
    sends: RateLimiter<UserId>,
    logins: RateLimiter<String>,
    /// Checked when the email is unknown, so that the answer takes as long as
    /// for a wrong password.
    decoy_hash: String,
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

/// A new secret for a session or an invite. Only its hash is stored. Two v4
/// UUIDs carry 244 random bits.
fn new_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

/// Lower-cases an email and checks its shape. Real checking is the mail
/// server's job; this only rejects what cannot be an address.
fn normalize_email(email: &str) -> Result<String> {
    let email = email.trim().to_lowercase();
    let valid = email.chars().count() <= MAX_EMAIL_CHARS
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        });
    if valid {
        Ok(email)
    } else {
        Err(ServiceError::InvalidEmail)
    }
}

fn check_password(password: &str) -> Result<()> {
    let length = password.chars().count();
    if (MIN_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&length) {
        Ok(())
    } else {
        Err(ServiceError::WeakPassword)
    }
}

/// Hashing is slow on purpose, so it runs off the async threads.
async fn hash_password(password: String) -> Option<String> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .ok()
            .map(|hash| hash.to_string())
    })
    .await
    .ok()
    .flatten()
}

async fn verify_password(password: String, stored: String) -> bool {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&stored).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    })
    .await
    .unwrap_or(false)
}

impl HouseholdService {
    pub async fn new(store: Arc<dyn Store>, config: ServiceConfig) -> Result<Self> {
        let head = store.head().await?;
        let (events, _) = broadcast::channel(config.fanout_capacity);
        let (task_events, _) = broadcast::channel(config.fanout_capacity);
        let (contact_events, _) = broadcast::channel(config.fanout_capacity);
        let (note_events, _) = broadcast::channel(config.fanout_capacity);
        let (entry_events, _) = broadcast::channel(config.fanout_capacity);
        Ok(Self {
            inner: Arc::new(Inner {
                sends: RateLimiter::new(config.send_limit),
                logins: RateLimiter::new(config.login_limit),
                decoy_hash: hash_password(Uuid::new_v4().to_string())
                    .await
                    .ok_or(ServiceError::Internal)?,
                store,
                config,
                events,
                task_events,
                contact_events,
                note_events,
                entry_events,
                published: Mutex::new(head),
            }),
        })
    }

    /// Creates an account and signs it in. The first account becomes the
    /// admin; later ones need the token of a working `invite` or the
    /// registration setting to be `open`. A given invite must work either way,
    /// and is used up.
    pub async fn register(
        &self,
        email: &str,
        password: &str,
        invite: Option<&str>,
    ) -> Result<LoginResponse> {
        let email = normalize_email(email)?;
        check_password(password)?;
        if !self.inner.logins.allow(email.clone()) {
            return Err(ServiceError::RateLimited);
        }
        let password_hash = hash_password(password.to_owned())
            .await
            .ok_or(ServiceError::Internal)?;
        let invite = invite.map(hash);
        let account = self
            .inner
            .store
            .register(&email, &password_hash, invite.as_deref(), now_ms())
            .await?;
        self.start_session(account).await
    }

    /// Signs in. A wrong password and an unknown email give the same error.
    pub async fn login(&self, email: &str, password: &str) -> Result<LoginResponse> {
        let email = normalize_email(email).map_err(|_| ServiceError::InvalidCredentials)?;
        if !self.inner.logins.allow(email.clone()) {
            return Err(ServiceError::RateLimited);
        }
        let found = self.inner.store.credentials(&email).await?;
        let stored = found
            .as_ref()
            .map_or(self.inner.decoy_hash.clone(), |(_, hash)| hash.clone());
        let matches = verify_password(password.to_owned(), stored).await;
        match found {
            Some((account, _)) if matches => self.start_session(account).await,
            _ => Err(ServiceError::InvalidCredentials),
        }
    }

    async fn start_session(&self, account: Account) -> Result<LoginResponse> {
        let token = new_token();
        let now = now_ms();
        let ttl = u64::try_from(self.inner.config.session_ttl.as_millis()).unwrap_or(u64::MAX);
        self.inner
            .store
            .create_session(account.user.id, &hash(&token), now.saturating_add(ttl), now)
            .await?;
        Ok(LoginResponse {
            token,
            user: account.user,
            is_admin: account.is_admin,
        })
    }

    /// Ends one session. Ending an unknown one is not an error.
    pub async fn logout(&self, token: &str) -> Result<()> {
        Ok(self.inner.store.end_session(&hash(token)).await?)
    }

    /// Changes the password after checking the current one, and ends every
    /// other session of the account.
    pub async fn change_password(&self, token: &str, current: &str, new: &str) -> Result<()> {
        let account = self.authenticate_account(token).await?;
        check_password(new)?;
        if !self.inner.logins.allow(format!("user:{}", account.user.id)) {
            return Err(ServiceError::RateLimited);
        }
        let stored = self
            .inner
            .store
            .password_hash(account.user.id)
            .await?
            .ok_or(ServiceError::Unauthorized)?;
        if !verify_password(current.to_owned(), stored).await {
            return Err(ServiceError::InvalidCredentials);
        }
        let new_hash = hash_password(new.to_owned())
            .await
            .ok_or(ServiceError::Internal)?;
        self.inner
            .store
            .change_password(account.user.id, &new_hash, &hash(token))
            .await?;
        Ok(())
    }

    /// The server settings. Only the admin may read them; anyone else gets
    /// [`ServiceError::NotFound`], as for a setting that does not exist.
    pub async fn settings(&self, token: &str) -> Result<ServerSettings> {
        self.require_admin(token).await?;
        Ok(ServerSettings {
            registration: self.inner.store.registration_mode().await?,
        })
    }

    /// Changes the server settings. Admin only, like [`settings`](Self::settings).
    pub async fn update_settings(
        &self,
        token: &str,
        settings: ServerSettings,
    ) -> Result<ServerSettings> {
        self.require_admin(token).await?;
        self.inner
            .store
            .set_registration_mode(settings.registration)
            .await?;
        Ok(settings)
    }

    /// Whether the invite with this token still works; if not, the error says
    /// why.
    pub async fn check_invite(&self, token: &str) -> Result<()> {
        let hash = hash(token);
        Ok(self.inner.store.check_invite(&hash, now_ms()).await?)
    }

    /// Creates an invite that works once, for `valid_days` days. Admin only,
    /// like [`settings`](Self::settings).
    pub async fn create_invite(
        &self,
        token: &str,
        valid_days: Option<u32>,
    ) -> Result<CreatedInvite> {
        self.require_admin(token).await?;
        let now = now_ms();
        let expires = expiry(valid_days, now)?;
        let invite_token = new_token();
        let invite = self
            .inner
            .store
            .create_invite(&hash(&invite_token), now, expires)
            .await?;
        Ok(CreatedInvite {
            token: invite_token,
            invite,
        })
    }

    /// The invites that still work. Admin only.
    pub async fn invites(&self, token: &str) -> Result<InvitesResponse> {
        self.require_admin(token).await?;
        let invites = self.inner.store.open_invites(now_ms()).await?;
        Ok(InvitesResponse { invites })
    }

    /// Stops an invite from working. Admin only.
    pub async fn cancel_invite(&self, token: &str, id: u64) -> Result<()> {
        self.require_admin(token).await?;
        Ok(self.inner.store.cancel_invite(id, now_ms()).await?)
    }

    /// Every admin action starts here. Whoever is not the admin gets
    /// [`ServiceError::NotFound`], signed in or not.
    pub async fn require_admin(&self, token: &str) -> Result<()> {
        match self.authenticate_account(token).await {
            Ok(account) if account.is_admin => Ok(()),
            Ok(_) | Err(ServiceError::Unauthorized) => Err(ServiceError::NotFound),
            Err(e) => Err(e),
        }
    }

    pub async fn authenticate(&self, token: &str) -> Result<User> {
        Ok(self.authenticate_account(token).await?.user)
    }

    /// The account behind a session token that exists and has not expired.
    pub async fn authenticate_account(&self, token: &str) -> Result<Account> {
        self.inner
            .store
            .account_for_token(&hash(token), now_ms())
            .await?
            .ok_or(ServiceError::Unauthorized)
    }

    /// The profile of the account behind the token. There is no way to ask for
    /// anyone else's.
    pub async fn profile(&self, token: &str) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.profile(user.id).await?)
    }

    /// Checks and applies a change to one's own profile.
    pub async fn update_profile(&self, token: &str, change: ProfileUpdate) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        let change = profile::check(change, now_ms())?;
        Ok(self.inner.store.update_profile(user.id, &change).await?)
    }

    /// One's own profile picture; [`ServiceError::NotFound`] without one.
    pub async fn picture(&self, token: &str) -> Result<Picture> {
        let user = self.authenticate(token).await?;
        let data = self.inner.store.picture(user.id).await?;
        let data = data.ok_or(ServiceError::NotFound)?;
        Ok(Picture {
            data: BASE64.encode(data),
        })
    }

    pub async fn set_picture(&self, token: &str, picture: Picture) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        let data = profile::check_picture(picture).await?;
        Ok(self.inner.store.set_picture(user.id, Some(&data)).await?)
    }

    pub async fn remove_picture(&self, token: &str) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.set_picture(user.id, None).await?)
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
        let tasks = self.inner.task_events.subscribe();
        let contacts = self.inner.contact_events.subscribe();
        let notes = self.inner.note_events.subscribe();
        let entries = self.inner.entry_events.subscribe();
        let limit = self.inner.config.replay_limit;
        let replay = match resume_from {
            Some(from) if from <= head && head - from <= u64::from(limit) => {
                let mut events = self.inner.store.events_after(from, limit).await?;
                events.retain(|e| e.seq <= head);
                Some(events)
            }
            _ => None,
        };
        Ok(Subscription {
            head,
            replay,
            live,
            tasks,
            contacts,
            notes,
            entries,
        })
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
