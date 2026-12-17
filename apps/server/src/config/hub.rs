use laravel::config::Section;

/// The Hub (#281): whether this server is one, and which one an instance
/// connects to by default.
#[derive(Clone, Section)]
pub struct Hub {
    /// Makes this server a Hub that other instances may register with. Off by
    /// default: a household server needs none of it.
    #[env("HUB_ENABLED", default = false)]
    pub enabled: bool,
    /// The Hub the admin is offered when connecting, such as
    /// `https://hub.example.org`. Empty offers none; the admin types one.
    #[env("HUB_URL", default = "")]
    pub url: String,
    /// Lets the Hub read the domain check over plain `http` and from this
    /// machine. Only for tests and development.
    #[env("HUB_ALLOW_HTTP", default = false)]
    pub allow_http: bool,
}
