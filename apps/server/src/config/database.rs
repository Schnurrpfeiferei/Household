use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// Postgres, at the address the README starts it on unless `DATABASE_URL` says
/// otherwise. There is no other database.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://household:household@127.0.0.1:5432/household"),
        )
        .apply_env(env);

    database
}
