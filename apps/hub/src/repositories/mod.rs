//! The Hub's storage in Postgres, on its own database (#299), through
//! Laravel's default connection, so that every query of a request or a test
//! joins its transaction. The schema is in `database/migrations`.

use laravel::db::sqlx::postgres::{PgQueryResult, PgRow};
use laravel::db::sqlx::{AssertSqlSafe, Postgres, Row};
use laravel::db::{self, Connection, Query};

mod dashboard;
mod instances;
mod league;
mod pvp;
mod social;
mod world;

pub use dashboard::{Overview, PLAYERS_PER_PAGE, PlayerPage, PlayerRow, Point};
pub use instances::{HubPlayer, StoredInstance};
pub use league::{ClosedHousehold, LeagueEntry};
pub use pvp::{BoardRow, NewDuel, Rating, StoredDuel, StoredTeam};
pub use social::StoredTrade;
pub use world::{StoredEvent, StoredRaid};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("storage failed: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// The Hub's tables.
#[derive(Debug, Clone, Copy, Default)]
pub struct Repository;

fn conn() -> Result<Connection<Postgres>> {
    Ok(db::default_connection_for::<Postgres>()?)
}

impl From<laravel::Error> for StoreError {
    fn from(error: laravel::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

impl From<laravel::db::sqlx::Error> for StoreError {
    fn from(error: laravel::db::sqlx::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

/// The ways a query ends that the SQL in this file relies on, with Laravel's
/// errors turned into [`StoreError`]s.
trait Fetch: Sized {
    async fn fetch_one(self) -> laravel::Result<PgRow>;
    async fn fetch_optional(self) -> laravel::Result<Option<PgRow>>;
    async fn fetch_all(self) -> laravel::Result<Vec<PgRow>>;
    async fn execute(self) -> laravel::Result<PgQueryResult>;
}

impl Fetch for Query<'_, Postgres> {
    async fn fetch_one(self) -> laravel::Result<PgRow> {
        self.select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("the query returned no row"))
    }

    async fn fetch_optional(self) -> laravel::Result<Option<PgRow>> {
        self.select_one().await
    }

    async fn fetch_all(self) -> laravel::Result<Vec<PgRow>> {
        self.select().await
    }

    async fn execute(self) -> laravel::Result<PgQueryResult> {
        self.statement().await
    }
}

/// Sequence numbers and ids are non-negative, so these casts are lossless.
fn to_db(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_db(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}
