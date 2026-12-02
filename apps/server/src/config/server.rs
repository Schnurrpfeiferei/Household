use laravel::config::server::Server;
use laravel::config::{self, Env};

/// Where the server listens unless `SERVER_PORT` says otherwise. The apps
/// expect it as their default server address.
pub const DEFAULT_PORT: u16 = 8080;

#[config::section]
fn server(env: &Env) -> Server {
    let mut server = Server::from_env(env);
    if env.get::<String>("SERVER_PORT").is_none() {
        server.port = DEFAULT_PORT;
    }
    server
}
