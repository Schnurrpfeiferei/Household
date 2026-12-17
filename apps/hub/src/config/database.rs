use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// Postgres, on a database of the Hub's own: it shares nothing with a household
/// server, so it can run on another machine. `DATABASE_URL` overrides it.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://household:household@127.0.0.1:5432/household_hub"),
        )
        .apply_env(env);

    database
}
