//! The application as tests run it: the one we ship, on a database of its own
//! per test.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests.
pub fn create() -> Application {
    configure().create()
}

/// The Postgres database the tests copy: `TEST_HUB_DATABASE_URL`, or the
/// server's `TEST_DATABASE_URL` with the database `household_hub`, so that the
/// Hub's copies never mix with the server's.
pub fn database_url() -> Option<String> {
    if let Ok(url) = std::env::var("TEST_HUB_DATABASE_URL") {
        return Some(url);
    }
    let url = std::env::var("TEST_DATABASE_URL").ok()?;
    let (base, _) = url.rsplit_once('/')?;
    Some(format!("{base}/household_hub"))
}

pub fn configure() -> ApplicationBuilder {
    let mut app = crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("BCRYPT_ROUNDS", "4"), ("INERTIA_SSR", "false")]);
    if let Some(url) = database_url() {
        app = app.with_env("DATABASE_URL", url);
    }
    app.refresh_database()
}
