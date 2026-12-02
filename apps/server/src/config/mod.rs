//! Settings of our own. Laravel's own sections (database, CORS, ...) have their
//! variables documented in its configuration guide.

use laravel::config::cors::{Allowed, Cors};
use laravel::config::server::Server;
use laravel::config::{self, Env, Section};

/// How often one client address may call the API.
#[derive(Clone, Section)]
pub struct ApiLimits {
    /// Every request to the API.
    #[env("REQUESTS_PER_MINUTE", default = 1200)]
    pub requests_per_minute: u32,
    /// Signing in, registering and checking invites: where passwords and
    /// invite links are guessed.
    #[env("SIGN_INS_PER_MINUTE", default = 30)]
    pub sign_ins_per_minute: u32,
}

/// Browser origins that may call the API from another origin, such as the web
/// app served on its own address, come from `CORS_ORIGINS`, separated by commas.
#[config::section]
fn cors(env: &Env) -> Cors {
    let listed: String = env.get("CORS_ORIGINS").unwrap_or_default();
    let mut origins: Vec<String> = listed
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect();
    if origins.is_empty() {
        // The Vite development server.
        origins.push("http://localhost:5173".to_owned());
    }
    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::only(["GET", "POST", "PUT", "DELETE"]),
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::only(["authorization", "content-type"]),
        exposed_headers: Vec::new(),
        max_age: None,
        credentials: false,
    }
}

/// Where the server listens unless `SERVER_PORT` says otherwise. The apps
/// expect it as their default server address.
pub const DEFAULT_PORT: u16 = 8080;

/// The proxies in front of the server, whose `X-Forwarded-For` it believes, as
/// addresses or networks separated by commas. Rate limits count the client
/// address behind them.
#[derive(Clone, Section)]
pub struct TrustedProxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub list: Vec<String>,
}

#[config::section]
fn server(env: &Env) -> Server {
    let mut server = Server::from_env(env);
    if env.get::<String>("SERVER_PORT").is_none() {
        server.port = DEFAULT_PORT;
    }
    server
}
