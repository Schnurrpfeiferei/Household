use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::protocol::note::MAX_NOTE_TEXT_CHARS;
use crate::protocol::profile::{Picture, Profile, ProfileUpdate};
use crate::protocol::rest::{
    CreatedInvite, DEFAULT_INVITE_DAYS, HistoryQuery, HistoryResponse, InvitesResponse,
    LoginResponse, MAX_INVITE_DAYS, ServerSettings,
};
use crate::protocol::task::MAX_TASK_NOTE_CHARS;
use crate::protocol::{
    Channel, ChannelId, DEFAULT_PAGE_SIZE, ErrorCode, MAX_EMAIL_CHARS, MAX_MESSAGE_CHARS,
    MAX_PAGE_SIZE, MAX_PASSWORD_CHARS, MIN_PASSWORD_CHARS, Sequenced, User, UserId, Uuid,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use laravel::hash;
use sha2::{Digest, Sha256};

use crate::rate_limit::{RateLimit, RateLimiter};
use crate::repositories::{Account, Inserted, InviteProblem, NewMessage, Repository, StoreError};
pub use hub::{HubCall, HubCaller, HubSettings};
pub use secret::Secret;

/// Where documents are kept and which the server takes.
#[derive(Debug, Clone)]
pub struct DocumentSettings {
    pub dir: std::path::PathBuf,
    pub max_bytes: u64,
    pub types: Vec<String>,
}

impl Default for DocumentSettings {
    fn default() -> Self {
        Self {
            dir: "storage/documents".into(),
            max_bytes: u64::from(crate::protocol::document::DEFAULT_MAX_MEGABYTES) * 1024 * 1024,
            types: crate::protocol::document::DEFAULT_TYPES
                .iter()
                .map(|t| (*t).to_owned())
                .collect(),
        }
    }
}

impl From<&crate::config::Documents> for DocumentSettings {
    fn from(config: &crate::config::Documents) -> Self {
        let listed: Vec<String> = config
            .types
            .split(',')
            .map(|t| t.trim().to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        let default = Self::default();
        Self {
            dir: config.dir.clone().into(),
            max_bytes: u64::from(config.max_mb) * 1024 * 1024,
            types: if listed.is_empty() {
                default.types
            } else {
                listed
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Where documents are kept.
    pub documents: DocumentSettings,
    /// Per-user limit on sent messages.
    pub send_limit: RateLimit,
    /// Per-email limit on sign-in attempts, whatever address they come from.
    pub login_limit: RateLimit,
    /// How long a session lasts.
    pub session_ttl: Duration,
    /// The key that encrypts secret settings. Without one none can be saved.
    pub secrets_key: Option<Secret>,
    /// Whether an import may load a page from this machine itself. Off, so that
    /// a link cannot reach the server's own services; tests and development
    /// turn it on to import from a page they serve.
    pub import_allow_loopback: bool,
    /// The programs that download and read short videos (#28).
    pub video_tools: crate::import::video::VideoPrograms,
    /// Whether this server is a Hub, and which Hub instances connect to (#281).
    pub hub: HubSettings,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            documents: DocumentSettings::default(),
            send_limit: RateLimit {
                burst: 30,
                per_second: 5.0,
            },
            login_limit: RateLimit {
                burst: 10,
                per_second: 0.1,
            },
            session_ttl: Duration::from_secs(30 * 24 * 3600),
            secrets_key: None,
            import_allow_loopback: false,
            video_tools: crate::import::video::VideoPrograms::default(),
            hub: HubSettings::default(),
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
    #[error("the item needs a name of 1 to 200 characters")]
    InvalidItemName,
    #[error("an item's place or note is too long")]
    ItemFieldTooLong,
    #[error("an item's quantity must be from 1 to 1000000")]
    InvalidItemQuantity,
    #[error("the wish needs a title of 1 to 200 characters")]
    InvalidWishTitle,
    #[error("a wish note is too long")]
    WishFieldTooLong,
    #[error("a wish link must be an http or https address")]
    InvalidWishLink,
    #[error("a plan needs a name of 1 to 200 characters")]
    InvalidPlanName,
    #[error("a meal needs a day, a slot (breakfast, midday or afternoon) and 1 to 1000 servings")]
    InvalidMealFields,
    #[error("the days are not a valid range of at most a year")]
    InvalidMealRange,
    #[error(
        "an expense needs an amount in whole cents, a day and a note of at most 500 characters"
    )]
    InvalidExpenseFields,
    #[error("a category needs a name of 1 to 100 characters")]
    InvalidCategoryName,
    #[error("the percentages of a split must add up to 100, for each person once")]
    InvalidSplit,
    #[error("the items of a converted receipt must add up to its total")]
    InvalidReceipt,
    #[error("that currency is not offered")]
    InvalidCurrency,
    #[error("a staple needs a name of 1 to 100 characters")]
    InvalidStapleName,
    #[error("the list or item needs a name of 1 to 200 characters")]
    InvalidShoppingName,
    #[error("a shopping amount must be above 0")]
    InvalidShoppingAmount,
    #[error("a shop is a short identifier of lower case letters, digits and dashes")]
    InvalidShoppingShop,
    #[error("a shopping unit must be one of the list, and needs an amount")]
    InvalidShoppingUnit,
    #[error("a document or folder needs a name of 1 to 200 characters")]
    InvalidDocumentName,
    #[error("the file is larger than the server accepts")]
    FileTooLarge,
    #[error("the server does not accept files of that type")]
    FileTypeNotAllowed,
    #[error(transparent)]
    InvalidRecipe(#[from] crate::protocol::recipe::RecipeProblem),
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
    #[error(
        "the server has no SECRETS_KEY, so it cannot save a secret; the operator sets one and restarts"
    )]
    SecretsKeyMissing,
    #[error(
        "SECRETS_KEY must be 32 random bytes in base64, for example from `openssl rand -base64 32`"
    )]
    InvalidSecretsKey,
    #[error("that is not a web address")]
    InvalidImportUrl,
    #[error("the server has no AI set up for this")]
    AiNotSetUp,
    #[error("the AI did not answer, or gave an answer that cannot be used")]
    AiFailed,
    #[error("that is not a link to a video of YouTube, Instagram or TikTok")]
    UnsupportedVideo,
    #[error("the text is longer than 20 000 characters")]
    ImportTextTooLong,
    #[error(transparent)]
    InvalidAi(#[from] crate::protocol::ai::AiSettingsProblem),
    #[error("too many attempts, slow down")]
    RateLimited,
    #[error("the pocket does not hold what that takes")]
    NotEnoughMaterials,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("that dungeon is not open yet, or the team is below its level")]
    DungeonLocked,
    #[error("that turn was already played")]
    StaleTurn,
    #[error("this server is not connected to a Hub")]
    HubUnavailable,
    #[error("the call is not signed by the instance, or was sent before")]
    BadSignature,
    #[error("the Hub banned this instance")]
    InstanceBanned,
    #[error("the domain check did not pass")]
    DomainCheckFailed,
    #[error("ranked play opens once the instance is out of probation")]
    NotRanked,
    #[error("that cannot be true: {0}")]
    Implausible(&'static str),
    #[error("the person has not opted in to that")]
    NotOptedIn,
    #[error("that was claimed already, or is not ready to claim")]
    AlreadyClaimed,
    #[error("only friends at the Hub may do that")]
    NotFriends,
    #[error("the daily limit of that is reached")]
    DailyLimit,
    /// The Hub refused a call of this instance, with its own code.
    #[error("the Hub said: {message}")]
    HubRefused { code: ErrorCode, message: String },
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
            Self::Store(StoreError::NoSuchItem) => ErrorCode::NotFound,
            Self::Store(StoreError::NoSuchWishlist) => ErrorCode::NotFound,
            Self::Store(StoreError::InvalidPerson) => ErrorCode::InvalidPerson,
            Self::InvalidWishTitle => ErrorCode::InvalidName,
            Self::WishFieldTooLong => ErrorCode::ItemFieldTooLong,
            Self::InvalidWishLink => ErrorCode::InvalidLink,
            Self::Store(StoreError::NoSuchDocument) => ErrorCode::NotFound,
            Self::Store(StoreError::NotUploader) => ErrorCode::NotOwner,
            Self::Store(StoreError::InvalidFolder) => ErrorCode::InvalidFolder,
            Self::InvalidDocumentName => ErrorCode::InvalidName,
            Self::FileTooLarge => ErrorCode::FileTooLarge,
            Self::FileTypeNotAllowed => ErrorCode::FileTypeNotAllowed,
            Self::Store(StoreError::NoSuchShopping) => ErrorCode::NotFound,
            Self::Store(StoreError::InvalidList) => ErrorCode::InvalidList,
            Self::Store(StoreError::NoSuchPantry) => ErrorCode::NotFound,
            Self::Store(StoreError::NoSuchMeal) => ErrorCode::NotFound,
            Self::Store(StoreError::InvalidMeal) | Self::InvalidMealFields => {
                ErrorCode::InvalidMeal
            }
            Self::Store(StoreError::EmptyRange) | Self::InvalidMealRange => ErrorCode::InvalidRange,
            Self::Store(StoreError::MealPrep) => ErrorCode::MealPrep,
            Self::Store(
                StoreError::NoSuchMoney
                | StoreError::NoSuchChest
                | StoreError::NoSuchCreature
                | StoreError::NoSuchEquipment
                | StoreError::NoSuchBoost
                | StoreError::NoSuchBattle,
            ) => ErrorCode::NotFound,
            Self::DungeonLocked => ErrorCode::DungeonLocked,
            Self::StaleTurn => ErrorCode::StaleTurn,
            Self::HubUnavailable => ErrorCode::HubUnavailable,
            Self::BadSignature => ErrorCode::BadSignature,
            Self::InstanceBanned => ErrorCode::InstanceBanned,
            Self::DomainCheckFailed => ErrorCode::DomainCheckFailed,
            Self::NotRanked => ErrorCode::NotRanked,
            Self::Implausible(_) => ErrorCode::Implausible,
            Self::NotOptedIn => ErrorCode::NotOptedIn,
            Self::AlreadyClaimed => ErrorCode::AlreadyClaimed,
            Self::NotFriends => ErrorCode::NotFriends,
            Self::DailyLimit => ErrorCode::DailyLimit,
            Self::HubRefused { code, .. } => *code,
            Self::Store(StoreError::InvalidExpense) | Self::InvalidExpenseFields => {
                ErrorCode::InvalidExpense
            }
            Self::InvalidCategoryName => ErrorCode::InvalidName,
            Self::InvalidCurrency => ErrorCode::InvalidCurrency,
            Self::InvalidSplit => ErrorCode::InvalidSplit,
            Self::Store(StoreError::InvalidReceipt) | Self::InvalidReceipt => {
                ErrorCode::InvalidReceipt
            }
            Self::Store(StoreError::InvalidSaving) => ErrorCode::InvalidSaving,
            Self::InvalidPlanName => ErrorCode::InvalidName,
            Self::InvalidStapleName => ErrorCode::InvalidName,
            Self::InvalidShoppingName => ErrorCode::InvalidName,
            Self::InvalidShoppingAmount => ErrorCode::InvalidAmount,
            Self::InvalidShoppingUnit => ErrorCode::InvalidUnit,
            Self::InvalidShoppingShop => ErrorCode::InvalidShop,
            Self::Store(StoreError::NoSuchRecipe) => ErrorCode::NotFound,
            Self::InvalidRecipe(problem) => {
                use crate::protocol::recipe::RecipeProblem;
                match problem {
                    RecipeProblem::Amount => ErrorCode::InvalidAmount,
                    RecipeProblem::Unit => ErrorCode::InvalidUnit,
                    RecipeProblem::Tag => ErrorCode::InvalidTag,
                    _ => ErrorCode::InvalidRecipe,
                }
            }
            Self::InvalidItemName => ErrorCode::InvalidName,
            Self::ItemFieldTooLong => ErrorCode::ItemFieldTooLong,
            Self::InvalidItemQuantity => ErrorCode::InvalidItemQuantity,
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
            Self::BadRequest | Self::Store(StoreError::AdminProtected) => ErrorCode::BadRequest,
            Self::EmptyMessage => ErrorCode::EmptyMessage,
            Self::MessageTooLong => ErrorCode::MessageTooLong,
            Self::RateLimited => ErrorCode::RateLimited,
            Self::NotEnoughMaterials => ErrorCode::NotEnoughMaterials,
            Self::SecretsKeyMissing => ErrorCode::SecretsKeyMissing,
            Self::InvalidImportUrl => ErrorCode::InvalidLink,
            Self::ImportTextTooLong => ErrorCode::ImportTextTooLong,
            Self::UnsupportedVideo => ErrorCode::UnsupportedVideo,
            Self::AiNotSetUp => ErrorCode::AiNotSetUp,
            Self::AiFailed => ErrorCode::AiFailed,
            Self::InvalidAi(_) => ErrorCode::InvalidSetting,
            Self::Store(StoreError::NoSuchImport) => ErrorCode::NotFound,
            Self::Store(StoreError::UnknownChannel) => ErrorCode::UnknownChannel,
            Self::Store(StoreError::Backend(_)) | Self::InvalidSecretsKey | Self::Internal => {
                ErrorCode::Internal
            }
        }
    }
}

const DAY_MS: u64 = 24 * 3600 * 1000;

type Result<T> = std::result::Result<T, ServiceError>;

mod admin;
mod ai_settings;
mod avatar;
mod battles;
mod boosts;
mod calendar;
mod contact;
mod document;
mod house;
mod household;
mod hub;
mod hub_league;
mod hub_pvp;
mod hub_social;
mod hub_world;
mod imports;
mod item;
mod meal;
mod money;
mod note;
mod online;
mod online_league;
mod online_pvp;
mod online_social;
mod online_world;
mod pantry;
mod profile;
mod quest;
mod recipe;
mod secret;
mod shopping;
mod task;
mod wishlist;
mod world;

/// When an invite created at `now` and meant to work for `valid_days` stops
/// working.
fn expiry(valid_days: Option<u32>, now: u64) -> Result<u64> {
    let days = valid_days.unwrap_or(DEFAULT_INVITE_DAYS);
    if !(1..=MAX_INVITE_DAYS).contains(&days) {
        return Err(ServiceError::InvalidSetting);
    }
    Ok(now.saturating_add(u64::from(days) * DAY_MS))
}

/// Accounts, sessions, profiles, households and the things households keep.
/// Registered once in the container; handlers take it as `Inject<HouseholdService>`.
pub struct HouseholdService {
    store: Repository,
    config: ServiceConfig,
    sends: RateLimiter<UserId>,
    logins: RateLimiter<String>,
    /// A valid hash nobody knows the password of.
    decoy_hash: String,
    /// Encrypts secret settings; absent when the operator gave no key.
    secrets: Option<laravel::crypt::Encrypter>,
    /// Calls per instance to this server as a Hub.
    hub_calls: RateLimiter<u64>,
    /// Registrations per domain at this server as a Hub.
    hub_registrations: RateLimiter<String>,
}

fn token_hash(token: &str) -> String {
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
    let within = (MIN_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&length);
    if within && password.len() <= hash::MAX_PASSWORD_BYTES {
        Ok(())
    } else {
        Err(ServiceError::WeakPassword)
    }
}

async fn hash_password(password: &str) -> Option<String> {
    hash::make(password).await.ok().map(String::from)
}

impl HouseholdService {
    pub async fn new(config: ServiceConfig) -> Result<Self> {
        let secrets = secret::encrypter(config.secrets_key.as_ref())?;
        Ok(Self {
            secrets,
            sends: RateLimiter::new(config.send_limit),
            logins: RateLimiter::new(config.login_limit),
            hub_calls: RateLimiter::new(RateLimit {
                burst: 120,
                per_second: 5.0,
            }),
            hub_registrations: RateLimiter::new(RateLimit {
                burst: 5,
                per_second: 1.0 / 60.0,
            }),
            decoy_hash: hash_password(&Uuid::new_v4().to_string())
                .await
                .ok_or(ServiceError::Internal)?,
            store: Repository,
            config,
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
        if !self.logins.allow(email.clone()) {
            return Err(ServiceError::RateLimited);
        }
        let password_hash = hash_password(password)
            .await
            .ok_or(ServiceError::Internal)?;
        let invite = invite.map(token_hash);
        let account = self
            .store
            .register(&email, &password_hash, invite.as_deref(), now_ms())
            .await?;
        self.start_session(account).await
    }

    /// Signs in. A wrong password and an unknown email give the same error.
    pub async fn login(&self, email: &str, password: &str) -> Result<LoginResponse> {
        let email = normalize_email(email).map_err(|_| ServiceError::InvalidCredentials)?;
        if !self.logins.allow(email.clone()) {
            return Err(ServiceError::RateLimited);
        }
        let found = self.store.credentials(&email).await?;
        // Checked when the email is unknown, so that the answer takes as long
        // as for a wrong password.
        let stored = found
            .as_ref()
            .map_or(self.decoy_hash.as_str(), |(_, hash)| hash.as_str());
        let matches = hash::check(password, stored).await;
        match found {
            Some((account, _)) if matches => self.start_session(account).await,
            _ => Err(ServiceError::InvalidCredentials),
        }
    }

    async fn start_session(&self, account: Account) -> Result<LoginResponse> {
        let token = new_token();
        let now = now_ms();
        let ttl = u64::try_from(self.config.session_ttl.as_millis()).unwrap_or(u64::MAX);
        self.store
            .create_session(
                account.user.id,
                &token_hash(&token),
                now.saturating_add(ttl),
                now,
            )
            .await?;
        Ok(LoginResponse {
            token,
            user: account.user,
            is_admin: account.is_admin,
        })
    }

    /// Ends one session. Ending an unknown one is not an error.
    pub async fn logout(&self, token: &str) -> Result<()> {
        Ok(self.store.end_session(&token_hash(token)).await?)
    }

    /// Changes the password after checking the current one, and ends every
    /// other session of the account.
    pub async fn change_password(&self, token: &str, current: &str, new: &str) -> Result<()> {
        let account = self.authenticate_account(token).await?;
        check_password(new)?;
        if !self.logins.allow(format!("user:{}", account.user.id)) {
            return Err(ServiceError::RateLimited);
        }
        let stored = self
            .store
            .password_hash(account.user.id)
            .await?
            .ok_or(ServiceError::Unauthorized)?;
        if !hash::check(current, &stored).await {
            return Err(ServiceError::InvalidCredentials);
        }
        let new_hash = hash_password(new).await.ok_or(ServiceError::Internal)?;
        self.store
            .change_password(account.user.id, &new_hash, &token_hash(token))
            .await?;
        Ok(())
    }

    /// The server settings. Only the admin may read them; anyone else gets
    /// [`ServiceError::NotFound`], as for a setting that does not exist.
    pub async fn settings(&self, token: &str) -> Result<ServerSettings> {
        self.require_admin(token).await?;
        Ok(ServerSettings {
            registration: self.store.registration_mode().await?,
        })
    }

    /// Changes the server settings. Admin only, like [`settings`](Self::settings).
    pub async fn update_settings(
        &self,
        token: &str,
        settings: ServerSettings,
    ) -> Result<ServerSettings> {
        self.require_admin(token).await?;
        self.store
            .set_registration_mode(settings.registration)
            .await?;
        Ok(settings)
    }

    /// Whether the invite with this token still works; if not, the error says
    /// why.
    pub async fn check_invite(&self, token: &str) -> Result<()> {
        let hash = token_hash(token);
        Ok(self.store.check_invite(&hash, now_ms()).await?)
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
            .store
            .create_invite(&token_hash(&invite_token), now, expires)
            .await?;
        Ok(CreatedInvite {
            token: invite_token,
            invite,
        })
    }

    /// The invites that still work. Admin only.
    pub async fn invites(&self, token: &str) -> Result<InvitesResponse> {
        self.require_admin(token).await?;
        let invites = self.store.open_invites(now_ms()).await?;
        Ok(InvitesResponse { invites })
    }

    /// Stops an invite from working. Admin only.
    pub async fn cancel_invite(&self, token: &str, id: u64) -> Result<()> {
        self.require_admin(token).await?;
        Ok(self.store.cancel_invite(id, now_ms()).await?)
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
        let account = self
            .store
            .account_for_token(&token_hash(token), now_ms())
            .await?
            .ok_or(ServiceError::Unauthorized)?;
        // Only for the dashboard's charts: a failure here is no reason to refuse.
        if let Err(error) = self.store.touch_activity(account.user.id).await {
            tracing::debug!(%error, "could not note the activity");
        }
        Ok(account)
    }

    /// The profile of the account behind the token. There is no way to ask for
    /// anyone else's.
    pub async fn profile(&self, token: &str) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        Ok(self.store.profile(user.id).await?)
    }

    /// Checks and applies a change to one's own profile.
    pub async fn update_profile(&self, token: &str, change: ProfileUpdate) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        let change = profile::check(change, now_ms())?;
        Ok(self.store.update_profile(user.id, &change).await?)
    }

    /// One's own profile picture; [`ServiceError::NotFound`] without one.
    pub async fn picture(&self, token: &str) -> Result<Picture> {
        let user = self.authenticate(token).await?;
        let data = self.store.picture(user.id).await?;
        let data = data.ok_or(ServiceError::NotFound)?;
        Ok(Picture {
            data: BASE64.encode(data),
        })
    }

    /// The picture of `owner`, who must be oneself or share a household with
    /// the caller; [`ServiceError::NotFound`] otherwise, and without a picture.
    pub async fn picture_of(&self, token: &str, owner: UserId) -> Result<Picture> {
        let user = self.authenticate(token).await?;
        let data = self.store.picture_seen_by(user.id, owner).await?;
        let data = data.ok_or(ServiceError::NotFound)?;
        Ok(Picture {
            data: BASE64.encode(data),
        })
    }

    pub async fn set_picture(&self, token: &str, picture: Picture) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        let data = profile::check_picture(picture).await?;
        Ok(self.store.set_picture(user.id, Some(&data)).await?)
    }

    pub async fn remove_picture(&self, token: &str) -> Result<Profile> {
        let user = self.authenticate(token).await?;
        Ok(self.store.set_picture(user.id, None).await?)
    }

    pub async fn channels(&self) -> Result<Vec<Channel>> {
        Ok(self.store.channels().await?)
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
        let (messages, has_more) = self.store.history(channel, query.before, limit).await?;
        Ok(HistoryResponse { messages, has_more })
    }

    /// Stores a message from `author`. Sending the same nonce again returns the
    /// first message and stores nothing.
    pub async fn send(
        &self,
        token: &str,
        channel: ChannelId,
        text: String,
        nonce: Uuid,
    ) -> Result<Sequenced> {
        let author = self.authenticate(token).await?;
        if text.trim().is_empty() {
            return Err(ServiceError::EmptyMessage);
        }
        if text.chars().count() > MAX_MESSAGE_CHARS {
            return Err(ServiceError::MessageTooLong);
        }
        if !self.sends.allow(author.id) {
            return Err(ServiceError::RateLimited);
        }
        let message = NewMessage {
            channel,
            author,
            text,
            nonce,
            sent_at_ms: now_ms(),
        };
        Ok(match self.store.insert_message(message).await? {
            Inserted::Created(event) | Inserted::Duplicate(event) => event,
        })
    }

    /// Whether the store answers.
    pub async fn healthy(&self) -> bool {
        self.store.head().await.is_ok()
    }
}
