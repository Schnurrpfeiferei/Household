//! Configuration comes from the environment:
//!
//! - `BIND_ADDR`: listen address, default `127.0.0.1:8080`
//! - `DATABASE_URL`: Postgres connection string. Without it, data lives in
//!   memory and is lost on exit.
//! - `CORS_ORIGINS`: comma separated browser origins, if the web app is served
//!   from another origin
//! - `RUST_LOG`: log filter, default `info`
//!
//! Sign-in takes a user name and no password. Do not expose this server to an
//! untrusted network.

use std::env;
use std::sync::Arc;

use anyhow::Context;
use server::HttpConfig;
use server_core::{HouseholdService, MemoryStore, PostgresStore, ServiceConfig, Store};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    // `server --health-check` lets a container probe itself without curl.
    if env::args().any(|arg| arg == "--health-check") {
        return health_check().await;
    }

    let store: Arc<dyn Store> = match env::var("DATABASE_URL") {
        Ok(url) => Arc::new(
            PostgresStore::connect(&url)
                .await
                .context("connecting to Postgres")?,
        ),
        Err(_) => {
            tracing::warn!("DATABASE_URL is not set: keeping data in memory");
            Arc::new(MemoryStore::default())
        }
    };
    let chat = HouseholdService::new(store, ServiceConfig::default()).await?;

    let mut config = HttpConfig::default();
    if let Ok(origins) = env::var("CORS_ORIGINS") {
        config.cors_origins = origins.split(',').map(|o| o.trim().to_owned()).collect();
    }

    let addr = bind_addr();
    let listener = TcpListener::bind(&addr)
        .await
        .with_context(|| format!("listening on {addr}"))?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    server::serve(listener, chat, config, shutdown_signal()).await?;
    tracing::info!("stopped");
    Ok(())
}

fn bind_addr() -> String {
    env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
}

async fn health_check() -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let port = bind_addr()
        .rsplit(':')
        .next()
        .context("BIND_ADDR has no port")?
        .to_owned();
    let mut stream = tokio::net::TcpStream::connect(format!("127.0.0.1:{port}")).await?;
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        protocol::rest::HEALTH_PATH
    );
    stream.write_all(request.as_bytes()).await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    anyhow::ensure!(response.starts_with("HTTP/1.1 200"), "unhealthy");
    Ok(())
}

/// Resolves on Ctrl-C, or on SIGTERM as sent by container runtimes.
async fn shutdown_signal() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}
