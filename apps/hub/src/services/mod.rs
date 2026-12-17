//! What the Hub does (#299): instances register, prove their domain and sign
//! every call ([`instances`]), and the game features hang off the signed call
//! in the files next to it. The dashboard's admin actions are here too; the
//! dashboard's pages check that the admin is signed in.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::protocol::error::ErrorCode;
use crate::protocol::recipe::RecipeProblem;
use crate::rate_limit::{RateLimit, RateLimiter};
use crate::repositories::{Repository, StoreError};

mod dashboard;
mod instances;
mod league;
mod pvp;
mod social;
mod world;

pub use instances::{HubCall, HubCaller};

/// What the Hub knows from its settings.
#[derive(Debug, Clone, Default)]
pub struct HubSettings {
    /// The domain check may use plain `http` and this machine. Tests and
    /// development only.
    pub allow_http: bool,
    /// Days a new instance waits before ranked play.
    pub probation_days: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("not found")]
    NotFound,
    #[error("that name is empty or too long")]
    InvalidName,
    #[error("that is not an email address")]
    InvalidEmail,
    #[error("that setting cannot be used")]
    InvalidSetting,
    #[error("the request could not be read")]
    BadRequest,
    #[error(transparent)]
    InvalidRecipe(#[from] RecipeProblem),
    #[error("too many attempts, slow down")]
    RateLimited,
    #[error(transparent)]
    Store(#[from] StoreError),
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
    #[error("internal error")]
    Internal,
}

impl ServiceError {
    /// The code an instance reads, the same as the household server's own.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::NotFound => ErrorCode::NotFound,
            Self::InvalidName => ErrorCode::InvalidName,
            Self::InvalidEmail => ErrorCode::InvalidEmail,
            Self::InvalidSetting => ErrorCode::InvalidSetting,
            Self::BadRequest => ErrorCode::BadRequest,
            Self::InvalidRecipe(problem) => match problem {
                RecipeProblem::Amount => ErrorCode::InvalidAmount,
                RecipeProblem::Unit => ErrorCode::InvalidUnit,
                RecipeProblem::Tag => ErrorCode::InvalidTag,
                _ => ErrorCode::InvalidRecipe,
            },
            Self::RateLimited => ErrorCode::RateLimited,
            Self::BadSignature => ErrorCode::BadSignature,
            Self::InstanceBanned => ErrorCode::InstanceBanned,
            Self::DomainCheckFailed => ErrorCode::DomainCheckFailed,
            Self::NotRanked => ErrorCode::NotRanked,
            Self::Implausible(_) => ErrorCode::Implausible,
            Self::NotOptedIn => ErrorCode::NotOptedIn,
            Self::AlreadyClaimed => ErrorCode::AlreadyClaimed,
            Self::NotFriends => ErrorCode::NotFriends,
            Self::DailyLimit => ErrorCode::DailyLimit,
            Self::Store(StoreError::Backend(_)) | Self::Internal => ErrorCode::Internal,
        }
    }
}

type Result<T> = std::result::Result<T, ServiceError>;

/// The Hub's work. Registered once in the container; handlers take it as
/// `Inject<HubService>`.
pub struct HubService {
    store: Repository,
    config: HubSettings,
    /// Calls per instance.
    hub_calls: RateLimiter<u64>,
    /// Registrations per domain.
    hub_registrations: RateLimiter<String>,
}

impl HubService {
    pub fn new(config: HubSettings) -> Self {
        Self {
            store: Repository,
            config,
            hub_calls: RateLimiter::new(RateLimit {
                burst: 120,
                per_second: 5.0,
            }),
            hub_registrations: RateLimiter::new(RateLimit {
                burst: 5,
                per_second: 1.0 / 60.0,
            }),
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

/// Today in UTC, `YYYY-MM-DD`.
pub fn today() -> String {
    jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
        .to_string()
}

/// A new secret, such as the challenge of the domain check. Two v4 UUIDs carry
/// 244 random bits.
fn new_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

/// Lower-cases an email and checks its shape.
fn normalize_email(email: &str) -> Result<String> {
    let email = email.trim().to_lowercase();
    let valid = email.chars().count() <= 254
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
