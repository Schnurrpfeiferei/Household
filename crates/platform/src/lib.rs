//! The I/O the client core needs, as traits implemented once per platform.
//!
//! No trait names a particular async runtime. Browsers are single threaded and
//! their objects cannot cross threads, so the `Send` and `Sync` bounds apply
//! to native targets only (see [`MaybeSend`]).

mod maybe_send;
pub mod memory;

use std::time::Duration;

pub use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
pub use maybe_send::{BoxFuture, MaybeSend, MaybeSync};

/// Failure reported by a platform implementation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    #[error("network error: {0}")]
    Network(String),
    #[error("storage error: {0}")]
    Storage(String),
}

pub type Result<T> = std::result::Result<T, PlatformError>;

/// Runs the core's background tasks on whatever executor the platform has.
pub trait Spawner: MaybeSend + MaybeSync {
    fn spawn(&self, task: BoxFuture<'static, ()>);
}

pub trait Clock: MaybeSend + MaybeSync {
    /// Milliseconds since the Unix epoch.
    fn now_ms(&self) -> u64;

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    /// Sent as `Authorization: Bearer <token>`.
    pub bearer: Option<String>,
    /// Sent with `Content-Type: application/json`.
    pub json_body: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub trait Http: MaybeSend + MaybeSync {
    /// Performs a request. A non-2xx status is a successful result.
    fn send(&self, request: HttpRequest) -> BoxFuture<'static, Result<HttpResponse>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketEvent {
    Text(String),
    /// The connection is gone. Nothing follows.
    Closed(Option<String>),
}

/// An open WebSocket, expressed as a pair of channels.
///
/// The implementation owns the actual socket. Dropping `outgoing` closes it.
/// The implementation closing `incoming` is equivalent to
/// [`SocketEvent::Closed`].
pub struct SocketConnection {
    pub outgoing: UnboundedSender<String>,
    pub incoming: UnboundedReceiver<SocketEvent>,
}

pub trait Socket: MaybeSend + MaybeSync {
    fn connect(&self, url: String) -> BoxFuture<'static, Result<SocketConnection>>;
}

/// Small non-secret settings.
pub trait Storage: MaybeSend + MaybeSync {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>>;
    fn set(&self, key: &str, value: &str) -> BoxFuture<'static, Result<()>>;
    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>>;
}

/// Secrets such as the session token.
pub trait Keychain: MaybeSend + MaybeSync {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>>;
    fn set(&self, key: &str, secret: &str) -> BoxFuture<'static, Result<()>>;
    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>>;
}
