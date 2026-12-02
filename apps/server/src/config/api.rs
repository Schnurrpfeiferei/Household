use laravel::config::Section;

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

/// The proxies in front of the server, whose `X-Forwarded-For` it believes, as
/// addresses or networks separated by commas. Rate limits count the client
/// address behind them.
#[derive(Clone, Section)]
pub struct TrustedProxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub list: Vec<String>,
}
