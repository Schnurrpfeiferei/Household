//! The Hub (#281): registration, signed calls, the domain check, probation
//! and bans, over the REST API on the real application.

use laravel::Application;
use laravel::testing::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use app::hub::signing;

fn hub_app() -> Application {
    app::testing::configure()
        .with_env("HUB_ALLOW_HTTP", "true")
        .create()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

/// An instance as a test drives it.
struct Instance {
    id: u64,
    secret: String,
    public: String,
    challenge: String,
}

fn keys() -> (String, String) {
    let (secret, public) = signing::new_key_pair().unwrap();
    (secret.to_string(), public)
}

async fn register(app: &Application, domain: &str, email: &str) -> (u16, Option<Instance>) {
    let (secret, public) = keys();
    register_with(app, domain, email, secret, public).await
}

async fn register_with(
    app: &Application,
    domain: &str,
    email: &str,
    secret: String,
    public: String,
) -> (u16, Option<Instance>) {
    let reply = app
        .post("/api/hub/register")
        .json(json!({"domain": domain, "email": email, "name": "Our home", "public_key": public}))
        .await;
    let status = reply.status().as_u16();
    if status != 200 {
        return (status, None);
    }
    let body = reply.json();
    (
        status,
        Some(Instance {
            id: body["instance"].as_u64().unwrap(),
            challenge: body["challenge"].as_str().unwrap().to_owned(),
            secret,
            public,
        }),
    )
}

async fn signed_at(
    app: &Application,
    instance: &Instance,
    method: &str,
    body: &str,
    time: u64,
    nonce: &str,
) -> (u16, serde_json::Value) {
    let signature = signing::sign(&instance.secret, method, time, nonce, body.as_bytes()).unwrap();
    let reply = app
        .post(format!("/api/hub/{method}"))
        .header("x-hub-instance", instance.id.to_string())
        .header("x-hub-time", time.to_string())
        .header("x-hub-nonce", nonce)
        .header("x-hub-signature", signature)
        .header("content-type", "application/json")
        .body(body.to_owned())
        .await;
    (reply.status().as_u16(), reply.json())
}

async fn signed(
    app: &Application,
    instance: &Instance,
    method: &str,
    body: &str,
) -> (u16, serde_json::Value) {
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    signed_at(app, instance, method, body, now_ms(), &nonce).await
}

/// Serves `body` at any path, to as many requests as come.
async fn serve(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut buffer = [0u8; 4096];
            let _ = socket.read(&mut buffer).await;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    addr.to_string()
}

/// Signs the Hub's admin up, and the cookies that keep them signed in.
async fn admin(app: &Application) -> laravel::testing::TestResponse {
    let reply = app
        .post("/register")
        .json(json!({"name": "Admin", "email": "admin@example.org", "password": "correct horse"}))
        .await;
    reply.assert_redirect_to("/");
    reply
}

#[laravel::test(app = hub_app)]
async fn only_signed_fresh_calls_get_through(app: Application) {
    let (status, instance) = register(&app, "home.example.org", "me@example.org").await;
    assert_eq!(status, 200);
    let instance = instance.unwrap();

    let (status, body) = signed(&app, &instance, "status", "{}").await;
    assert_eq!(status, 200);
    assert_eq!(body["domain"], "home.example.org");
    assert_eq!(body["verified"], false);
    assert_eq!(body["ranked"], false);

    // No signature.
    let reply = app.post("/api/hub/status").json(json!({})).await;
    assert_eq!(reply.status().as_u16(), 401);
    assert_eq!(reply.json()["code"], "bad_signature");

    // Signed by someone else.
    let (other_secret, _) = keys();
    let forged = Instance {
        secret: other_secret,
        ..Instance {
            id: instance.id,
            secret: String::new(),
            public: instance.public.clone(),
            challenge: String::new(),
        }
    };
    assert_eq!(signed(&app, &forged, "status", "{}").await.0, 401);

    // The same nonce twice.
    let time = now_ms();
    assert_eq!(
        signed_at(&app, &instance, "status", "{}", time, "n-1")
            .await
            .0,
        200
    );
    assert_eq!(
        signed_at(&app, &instance, "status", "{}", time, "n-1")
            .await
            .0,
        401
    );

    // A time long gone.
    let old = time - 10 * 60 * 1000;
    assert_eq!(
        signed_at(&app, &instance, "status", "{}", old, "n-2")
            .await
            .0,
        401
    );

    // An unknown method.
    assert_eq!(signed(&app, &instance, "nothing", "{}").await.0, 404);
}

#[laravel::test(app = hub_app)]
async fn registration_checks_what_it_gets(app: Application) {
    for (domain, email, key) in [
        ("not a domain", "me@example.org", keys().1),
        ("home.example.org", "nobody", keys().1),
        ("home.example.org", "me@example.org", "abc".to_owned()),
    ] {
        let reply = app
            .post("/api/hub/register")
            .json(json!({"domain": domain, "email": email, "name": "Home", "public_key": key}))
            .await;
        assert_eq!(reply.status().as_u16(), 400, "{domain} {email}");
    }
}

#[laravel::test(app = hub_app)]
async fn the_domain_check_starts_probation(app: Application) {
    // The domain serves the wrong text first.
    let wrong = serve("something else".to_owned()).await;
    let (_, instance) = register(&app, &wrong, "me@example.org").await;
    let instance = instance.unwrap();
    let (status, body) = signed(&app, &instance, "verify", "{}").await;
    assert_eq!(status, 400);
    assert_eq!(body["code"], "domain_check_failed");

    // A domain that serves the challenge passes.
    let (secret, public) = keys();
    let domain = {
        // The challenge is only known after registering, so register first
        // with a placeholder domain and serve on the real one.
        let listener_body = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let shared = listener_body.clone();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0u8; 4096];
                let n = socket.read(&mut buffer).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..n]).to_string();
                let text = shared.lock().unwrap().clone();
                let (status, text) = if request.starts_with("GET /.well-known/household-hub ") {
                    ("200 OK", text)
                } else {
                    ("404 Not Found", String::new())
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        (addr.to_string(), listener_body)
    };
    let (_, good) = register_with(&app, &domain.0, "you@example.org", secret, public).await;
    let good = good.unwrap();
    *domain.1.lock().unwrap() = format!("{}\n", good.challenge);
    let (status, body) = signed(&app, &good, "verify", "{}").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["verified"], true);
    assert_eq!(body["ranked"], false);
    let until = body["probation_until_ms"].as_u64().unwrap();
    let week = 7 * 24 * 3600 * 1000;
    assert!(until > now_ms() + week - 60_000 && until <= now_ms() + week);
}

#[laravel::test(app = hub_app)]
async fn a_new_key_for_a_verified_domain_waits_for_the_check(app: Application) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let domain = listener.local_addr().unwrap().to_string();
    drop(listener);
    let (_, first) = register(&app, &domain, "me@example.org").await;
    let first = first.unwrap();
    // Verify the first key by serving its challenge on that very port.
    let served = TcpListener::bind(&domain).await.unwrap();
    let challenge = first.challenge.clone();
    let server = tokio::spawn(async move {
        let (mut socket, _) = served.accept().await.unwrap();
        let mut buffer = [0u8; 4096];
        let _ = socket.read(&mut buffer).await;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{challenge}",
            challenge.len()
        );
        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.shutdown().await;
    });
    assert_eq!(signed(&app, &first, "verify", "{}").await.0, 200);
    server.await.unwrap();

    // Someone registers the same domain with a key of their own.
    let (_, second) = register(&app, &domain, "thief@example.org").await;
    let second = second.unwrap();
    assert_eq!(second.id, first.id);
    // The old key still works, the new one only for the check, which fails.
    assert_eq!(signed(&app, &first, "status", "{}").await.0, 200);
    assert_eq!(signed(&app, &second, "status", "{}").await.0, 401);
    assert_eq!(signed(&app, &second, "verify", "{}").await.0, 400);
    assert_eq!(signed(&app, &first, "status", "{}").await.0, 200);
}

#[laravel::test(app = hub_app)]
async fn a_banned_instance_is_shut_out(app: Application) {
    let signed_in = admin(&app).await;
    let (_, instance) = register(&app, "bad.example.org", "bad@example.org").await;
    let instance = instance.unwrap();

    app.get("/servers")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Servers")
        .equals("servers.0.domain", "bad.example.org");

    app.put(format!("/servers/{}/ban", instance.id))
        .with_cookies_from(&signed_in)
        .json(json!({"reason": "made-up stats"}))
        .await
        .assert_redirect();

    let (status, body) = signed(&app, &instance, "status", "{}").await;
    assert_eq!(status, 403);
    assert_eq!(body["code"], "instance_banned");
    // Neither the domain nor the email registers again.
    assert_eq!(
        register(&app, "bad.example.org", "new@example.org").await.0,
        403
    );
    assert_eq!(
        register(&app, "other.example.org", "bad@example.org")
            .await
            .0,
        403
    );

    app.get("/servers")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("servers.0.banned", true)
        .equals("servers.0.ban_reason", "made-up stats");

    app.put(format!("/servers/{}/ban", instance.id))
        .with_cookies_from(&signed_in)
        .json(json!({}))
        .await
        .assert_redirect();
    assert_eq!(signed(&app, &instance, "status", "{}").await.0, 200);

    // A guest gets nothing of it.
    let reply = app
        .put(format!("/servers/{}/ban", instance.id))
        .json(json!({"reason": "x"}))
        .await;
    assert_eq!(reply.status().as_u16(), 401);
    app.get("/servers").await.assert_redirect_to("/login");
    assert_eq!(signed(&app, &instance, "status", "{}").await.0, 200);
}
