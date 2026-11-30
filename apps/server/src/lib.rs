//! HTTP and WebSocket front end for [`server_core`]. A library, so that tests
//! can run the real server in-process.

mod http;
mod ws;

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use server_core::{HouseholdService, RateLimit, RateLimiter};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// How long shutdown waits for WebSockets to finish closing.
const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Browser origins allowed to call the REST API from another origin.
    pub cors_origins: Vec<String>,
    /// Per client address limit on REST requests.
    pub request_limit: RateLimit,
    /// Per client address limit on sign-in and registration attempts.
    pub sign_in_limit: RateLimit,
    /// How many reverse proxies sit in front of the server and append to
    /// `X-Forwarded-For`. Zero ignores the header, since a client could forge it.
    pub proxy_hops: usize,
    /// A connection must send `Hello` within this long.
    pub hello_timeout: Duration,
    /// A connection that sends nothing for this long is closed.
    pub idle_timeout: Duration,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            // The Vite development server.
            cors_origins: vec!["http://localhost:5173".to_owned()],
            request_limit: RateLimit {
                burst: 100,
                per_second: 20.0,
            },
            sign_in_limit: RateLimit {
                burst: 20,
                per_second: 0.5,
            },
            proxy_hops: 0,
            hello_timeout: Duration::from_secs(10),
            idle_timeout: Duration::from_secs(90),
        }
    }
}

#[derive(Clone)]
struct AppState {
    chat: HouseholdService,
    config: Arc<HttpConfig>,
    requests: Arc<RateLimiter<std::net::IpAddr>>,
    sign_ins: Arc<RateLimiter<std::net::IpAddr>>,
    shutdown: CancellationToken,
    connections: TaskTracker,
}

/// Serves until `shutdown` resolves, then stops accepting, closes every
/// WebSocket with "going away" and waits for them to drain.
pub async fn serve(
    listener: TcpListener,
    chat: HouseholdService,
    config: HttpConfig,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let state = AppState {
        chat,
        requests: Arc::new(RateLimiter::new(config.request_limit)),
        sign_ins: Arc::new(RateLimiter::new(config.sign_in_limit)),
        config: Arc::new(config),
        shutdown: CancellationToken::new(),
        connections: TaskTracker::new(),
    };
    let token = state.shutdown.clone();
    let connections = state.connections.clone();
    let app: Router = http::router(state);

    let signal = {
        let token = token.clone();
        async move {
            shutdown.await;
            token.cancel();
        }
    };
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(signal)
    .await?;

    connections.close();
    if tokio::time::timeout(DRAIN_TIMEOUT, connections.wait())
        .await
        .is_err()
    {
        tracing::warn!(open = connections.len(), "gave up draining connections");
    }
    Ok(())
}
