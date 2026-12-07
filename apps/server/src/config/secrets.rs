use laravel::config::Section;

/// The key that encrypts secret server settings, such as the AI provider key.
#[derive(Clone, Section)]
pub struct Secrets {
    /// 32 random bytes in base64 (`openssl rand -base64 32`). Empty means no
    /// secret can be saved. Keep it out of database backups; changing it makes
    /// stored secrets unreadable until the admin enters them again.
    #[env("SECRETS_KEY", default = "")]
    pub key: String,
}
