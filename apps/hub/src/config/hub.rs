use laravel::config::Section;

/// How the Hub treats the instances that register (#281).
#[derive(Clone, Section)]
pub struct Hub {
    /// Lets the domain check use plain `http` and this machine. Only for tests
    /// and development.
    #[env("HUB_ALLOW_HTTP", default = false)]
    pub allow_http: bool,
    /// Days after the domain check in which an instance has no ranked play.
    #[env("HUB_PROBATION_DAYS", default = 7)]
    pub probation_days: u64,
}
