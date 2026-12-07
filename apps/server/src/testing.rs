//! The application as tests run it: the one we ship, on a database of its own
//! per test.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Where the tests of this run keep uploaded documents.
pub fn documents_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("household-test-documents-{}", std::process::id()))
}

/// The key the tests encrypt secret settings with. It protects nothing.
pub const TEST_SECRETS_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

/// `TEST_DATABASE_URL` names the Postgres server to test on. Each test gets a
/// copy of its database, so the role needs to be allowed to create databases.
pub fn configure() -> ApplicationBuilder {
    let mut app = crate::configure().for_testing(env!("CARGO_MANIFEST_DIR"));
    if let Ok(url) = std::env::var("TEST_DATABASE_URL") {
        app = app.with_env("DATABASE_URL", url);
    }
    app = app.with_env("SECRETS_KEY", TEST_SECRETS_KEY);
    // Tests serve the pages they import from this machine.
    app = app.with_env("IMPORT_ALLOW_LOOPBACK", "true");
    app = app.with_env("DOCUMENTS_DIR", documents_dir().display().to_string());
    app.refresh_database()
}

pub fn create() -> Application {
    configure().create()
}
