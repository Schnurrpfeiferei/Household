use laravel::config::Section;

/// Importing a recipe from a web page.
#[derive(Clone, Section)]
pub struct Imports {
    /// Lets an import load a page from this machine itself (`127.0.0.1`). Off
    /// by default, so that a link cannot reach the server's own services; only
    /// tests and development, which serve a page of their own, turn it on.
    /// Other private networks stay refused either way.
    #[env("IMPORT_ALLOW_LOOPBACK", default = false)]
    pub allow_loopback: bool,
}
