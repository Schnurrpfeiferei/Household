//! Starts the server, or runs one of Laravel's commands such as `migrate --force`.
//!
//! `server --health-check` lets a container probe itself without curl.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    if std::env::args().any(|arg| arg == "--health-check") {
        return if healthy() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    app::configure().run()
}

fn healthy() -> bool {
    let port =
        std::env::var("SERVER_PORT").unwrap_or_else(|_| app::config::DEFAULT_PORT.to_string());
    let Ok(mut stream) = TcpStream::connect(format!("127.0.0.1:{port}")) else {
        return false;
    };
    let timeout = Some(Duration::from_secs(2));
    if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
        return false;
    }
    // The server answers only for the host in `APP_URL` and its subdomains, so
    // the probe asks for that one.
    let app_url = std::env::var("APP_URL").unwrap_or_default();
    let host = app_url
        .split_once("://")
        .map_or(app_url.as_str(), |(_, rest)| rest)
        .split(['/', '?', '#'])
        .next()
        .filter(|host| !host.is_empty())
        .unwrap_or("localhost");
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n",
        app::protocol::rest::HEALTH_PATH
    );
    let mut response = String::new();
    stream.write_all(request.as_bytes()).is_ok()
        && stream.read_to_string(&mut response).is_ok()
        && response.starts_with("HTTP/1.1 200")
}
