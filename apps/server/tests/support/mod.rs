//! A real Hub for the server's tests (#299): the Hub app (`apps/hub`) as its
//! own process on a test database of its own, reachable over HTTP, and a stand-in for
//! this server's domain that serves the Hub's challenge. The server talks to
//! it exactly as to a Hub elsewhere: signed calls over HTTP.

#![allow(dead_code)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use laravel::Application;
use laravel::db::sqlx::{self, Connection as _};
use laravel::testing::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// The Hub as a test drives it: the `hub` binary, serving on a port of this
/// machine, on a database of its own. It stops when the test drops it.
pub struct TestHub {
    /// Where the server reaches it, such as `http://127.0.0.1:41234`.
    pub url: String,
    /// The Hub's own database, for tests that set up or read its rows.
    pub database: String,
    process: Child,
    /// The dashboard's session cookies once [`hub_admin`] signed up.
    cookies: Mutex<HashMap<String, String>>,
}

impl Drop for TestHub {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The workspace's `target/debug/hub`, built once per test binary.
///
/// The Hub is a Laravel for Rust application like the server, and both
/// register their routes, pages and migrations with the framework when they
/// are linked, so the Hub runs as its own process, as it does in production.
fn hub_binary() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let status = Command::new(env!("CARGO"))
            .args(["build", "--quiet", "-p", "hub", "--bin", "hub"])
            .current_dir(&workspace)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "the Hub builds");
        std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| workspace.join("target"))
            .join("debug/hub")
    })
}

/// A database of the test's own for the Hub, made empty, and its URL.
async fn hub_database() -> String {
    let base = std::env::var("TEST_HUB_DATABASE_URL")
        .or_else(|_| std::env::var("TEST_DATABASE_URL"))
        .expect("TEST_DATABASE_URL is set for the online tests");
    let (server, _) = base.rsplit_once('/').unwrap();
    let test = std::thread::current().name().unwrap_or("hub").to_owned();
    let binary = std::env::current_exe().unwrap();
    let binary = binary.file_name().unwrap().to_string_lossy();
    let binary = binary.split('-').next().unwrap_or("tests");
    let name: String = format!("hubt_{binary}_{test}")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(63)
        .collect();
    let mut admin = sqlx::PgConnection::connect(&format!("{server}/postgres"))
        .await
        .or(sqlx::PgConnection::connect(&base).await)
        .expect("Postgres is reachable");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS {name} WITH (FORCE)"
    )))
    .execute(&mut admin)
    .await
    .unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
        .execute(&mut admin)
        .await
        .unwrap();
    format!("{server}/{name}")
}

/// Starts a Hub with no probation, which reads domain checks over plain
/// `http` from this machine.
pub async fn start_hub() -> TestHub {
    let binary = hub_binary();
    let database = hub_database().await;
    let port = {
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        probe.local_addr().unwrap().port()
    };
    let url = format!("http://127.0.0.1:{port}");
    let hub_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../hub");
    let command = |args: &[&str]| {
        let mut command = Command::new(binary);
        command
            .args(args)
            .current_dir(&hub_dir)
            .env("APP_ENV", "local")
            .env("APP_URL", &url)
            .env(
                "APP_KEY",
                "base64:aHViLXRlc3Qta2V5LWZvci1zZXJ2ZXItdGVzdHMtMzI=",
            )
            .env("DATABASE_URL", &database)
            .env("BCRYPT_ROUNDS", "4")
            .env("INERTIA_SSR", "false")
            .env("HUB_ALLOW_HTTP", "true")
            .env("HUB_PROBATION_DAYS", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        command
    };
    let status = command(&["migrate", "--force", "--no-interaction", "--quiet"])
        .status()
        .unwrap();
    assert!(status.success(), "the Hub's migrations run");
    let process = command(&["serve", "--host", "127.0.0.1", "--port", &port.to_string()])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let hub = TestHub {
        url,
        database,
        process,
        cookies: Mutex::new(HashMap::new()),
    };
    for _ in 0..200 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return hub;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the Hub did not start on port {port}");
}

/// An answer from the Hub.
pub struct HubReply {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

impl HubReply {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or(serde_json::Value::Null)
    }
}

impl TestHub {
    async fn connection(&self) -> sqlx::PgConnection {
        sqlx::PgConnection::connect(&self.database).await.unwrap()
    }

    /// Runs `statement` on the Hub's database.
    pub async fn sql(&self, statement: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement.to_owned()))
            .execute(&mut self.connection().await)
            .await
            .unwrap();
    }

    /// The one number `query` reads from the Hub's database.
    pub async fn number(&self, query: &str) -> i64 {
        use sqlx::Row as _;
        sqlx::query(sqlx::AssertSqlSafe(query.to_owned()))
            .fetch_one(&mut self.connection().await)
            .await
            .unwrap()
            .get::<i64, _>(0)
    }

    /// Sends one request to the Hub's dashboard as a browser on its own pages
    /// would, with the session's cookies, and keeps the cookies it sets.
    pub async fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> HubReply {
        let port = self.url.rsplit(':').next().unwrap();
        let mut socket = TcpStream::connect(format!("127.0.0.1:{port}"))
            .await
            .unwrap();
        let body = body.map(|b| b.to_string()).unwrap_or_default();
        let cookies = self
            .cookies
            .lock()
            .unwrap()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Accept: application/json\r\nContent-Type: application/json\r\n\
             Sec-Fetch-Site: same-origin\r\nCookie: {cookies}\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(request.as_bytes()).await.unwrap();
        let mut answer = Vec::new();
        socket.read_to_end(&mut answer).await.unwrap();
        let answer = String::from_utf8_lossy(&answer).to_string();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
        let mut lines = head.split("\r\n");
        let status = lines
            .next()
            .and_then(|l| l.split(' ').nth(1))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let mut location = None;
        for line in lines {
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            match name.trim().to_ascii_lowercase().as_str() {
                "location" => location = Some(value.to_owned()),
                "set-cookie" => {
                    if let Some((k, v)) = value.split(';').next().unwrap().split_once('=') {
                        self.cookies
                            .lock()
                            .unwrap()
                            .insert(k.to_owned(), v.to_owned());
                    }
                }
                _ => {}
            }
        }
        HubReply {
            status,
            location,
            body: body.to_owned(),
        }
    }
}

/// A stand-in for this server's domain: it serves whatever challenge is put
/// in it at `/.well-known/household-hub`.
pub struct Domain {
    pub name: String,
    challenge: Arc<Mutex<String>>,
}

impl Domain {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let name = listener.local_addr().unwrap().to_string();
        let challenge = Arc::new(Mutex::new(String::new()));
        let served = challenge.clone();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0u8; 4096];
                let _ = socket.read(&mut buffer).await;
                let text = served.lock().unwrap().clone();
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        Self { name, challenge }
    }

    pub fn serve(&self, challenge: &str) {
        *self.challenge.lock().unwrap() = challenge.to_owned();
    }
}

/// The server as the online tests run it: it may reach a Hub over `http`.
pub fn server() -> Application {
    app::testing::configure()
        .with_env("HUB_ALLOW_HTTP", "true")
        .create()
}

/// Connects `app` to `hub` as its admin (`admin` is the admin's token), passes
/// the domain check, and returns the connection as the admin sees it. With no
/// probation at the test Hub, the server is ranked at once.
pub async fn connect(app: &Application, hub: &TestHub, admin: &str) -> serde_json::Value {
    let domain = Domain::start().await;
    let reply = app
        .put("/api/admin/hub")
        .token(admin)
        .json(json!({
            "url": hub.url,
            "domain": domain.name,
            "email": "admin@example.org",
            "name": "Friends",
        }))
        .await;
    reply.assert_ok();
    let challenge = app.get("/.well-known/household-hub").await.text();
    domain.serve(challenge.trim());
    let reply = app.post("/api/admin/hub/verify").token(admin).await;
    reply.assert_ok();
    // The stand-in stays up for checks the test runs again.
    std::mem::forget(domain);
    reply.json()
}

/// Signs the Hub's admin up; later [`TestHub::send`] calls are theirs.
pub async fn hub_admin(hub: &TestHub) {
    let reply = hub
        .send(
            "POST",
            "/register",
            Some(
                json!({"name": "Admin", "email": "admin@example.org", "password": "correct horse"}),
            ),
        )
        .await;
    assert!(
        (300..400).contains(&reply.status),
        "the Hub's admin signs up: {} {}",
        reply.status,
        reply.body
    );
}
