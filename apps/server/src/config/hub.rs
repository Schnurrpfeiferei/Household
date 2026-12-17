use laravel::config::Section;

/// The Hub an instance connects to (#282). The Hub itself is an app of its own
/// (`apps/hub`).
#[derive(Clone, Section)]
pub struct Hub {
    /// The Hub the admin is offered when connecting, such as
    /// `https://hub.example.org`. Empty offers none; the admin types one.
    #[env("HUB_URL", default = "")]
    pub url: String,
    /// Lets the server reach a Hub over plain `http`. Only for tests and
    /// development.
    #[env("HUB_ALLOW_HTTP", default = false)]
    pub allow_http: bool,
}
