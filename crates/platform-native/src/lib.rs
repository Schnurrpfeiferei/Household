//! Platform implementations for desktop, iOS, Android and tests: tokio for
//! tasks and timers, reqwest for HTTP, tokio-tungstenite for WebSockets and a
//! JSON file for settings.
//!
//! The keychain is OS specific, so each shell supplies its own.

mod file_store;
mod http;
mod runtime;
mod socket;

pub use file_store::FileStore;
pub use http::NativeHttp;
pub use runtime::{NativeClock, NativeRuntime, TokioSpawner};
pub use socket::NativeSocket;

/// Selects `ring` as the TLS provider. Safe to call more than once.
pub(crate) fn install_tls_provider() {
    // An error only means a provider is already installed.
    let _ = rustls::crypto::ring::default_provider().install_default();
}
