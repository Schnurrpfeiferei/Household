//! What the server does, independent of how it is reached: accounts, history,
//! sending with idempotency, sequenced fan-out and resume.
//!
//! One instance owns the event stream. Running several instances would need an
//! external bus (Redis or NATS) between them.

mod memory;
#[cfg(feature = "postgres")]
mod postgres;
mod profile;
mod rate_limit;
mod service;
mod store;

pub use memory::MemoryStore;
#[cfg(feature = "postgres")]
pub use postgres::PostgresStore;
pub use rate_limit::{RateLimit, RateLimiter};
pub use service::{
    ContactEvent, HouseholdService, ServiceConfig, ServiceError, Subscription, TaskEvent,
};
pub use store::{
    Account, ContactChange, DEFAULT_CHANNELS, Inserted, InviteProblem, NewMessage, Offer, Store,
    HouseholdService, NoteEvent, ServiceConfig, ServiceError, Subscription, TaskEvent,
};
pub use store::{
    Account, DEFAULT_CHANNELS, Inserted, InviteProblem, NewMessage, NoteChange, Offer, Store,
    StoreError, TaskChange,
};
