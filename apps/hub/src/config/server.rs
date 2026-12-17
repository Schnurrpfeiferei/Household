use laravel::config::server::Server;
use laravel::config::{self, Env};

/// Where the Hub listens unless `SERVER_PORT` says otherwise: next to a
/// household server on the same machine, which takes 8080.
pub const DEFAULT_PORT: u16 = 8090;

#[config::section]
fn server(env: &Env) -> Server {
    let mut server = Server::from_env(env);
    if env.get::<String>("SERVER_PORT").is_none() {
        server.port = DEFAULT_PORT;
    }
    server
}
