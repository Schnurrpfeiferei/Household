//! Connecting an instance to a Hub and opting in (#282), over the REST API
//! on the real application.

use laravel::Application;
use laravel::http::client;
use laravel::testing::prelude::*;

use app::hub::signing;

/// A server that is its own Hub, as for a friends-only group.
fn own_hub() -> Application {
    app::testing::configure()
        .with_env("HUB_ENABLED", "true")
        .create()
}

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

async fn open_registration(app: &Application, admin: &str) {
    app.put("/api/admin/settings")
        .token(admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
}

#[laravel::test]
async fn without_a_connection_nothing_is_shared(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let reply = app.get("/api/online").token(&token).await;
    reply.assert_ok();
    assert_eq!(reply.json()["available"], false);
    assert_eq!(reply.json()["opted_in"], false);
    let reply = app
        .put("/api/online")
        .token(&token)
        .json(json!({"public_name": "Ada", "share_stats": false}))
        .await;
    assert_eq!(reply.status().as_u16(), 409);
    assert_eq!(reply.json()["code"], "hub_unavailable");
    assert_eq!(
        app.get("/.well-known/household-hub")
            .await
            .status()
            .as_u16(),
        404
    );
    let reply = app.get("/api/admin/hub").token(&token).await;
    reply.assert_ok();
    assert_eq!(reply.json()["connected"], false);
    assert_eq!(reply.json()["can_be_own_hub"], false);
}

#[laravel::test(app = own_hub)]
async fn a_server_can_be_its_own_hub(app: Application) {
    let admin = register(&app, "admin@example.org").await;
    open_registration(&app, &admin).await;
    let reply = app
        .put("/api/admin/hub")
        .token(&admin)
        .json(json!({"url": null, "name": "Our friends"}))
        .await;
    reply.assert_ok();
    let body = reply.json();
    assert_eq!(body["connected"], true);
    assert_eq!(body["url"], serde_json::Value::Null);
    assert_eq!(body["status"]["verified"], true);
    // The Hub itself has no probation.
    assert_eq!(body["status"]["ranked"], true);

    // Someone who did not opt in is unknown to the Hub.
    let bea = register(&app, "bea@example.org").await;
    let reply = app.get("/api/online").token(&bea).await;
    assert_eq!(reply.json()["available"], true);
    assert_eq!(reply.json()["opted_in"], false);

    let reply = app
        .put("/api/online")
        .token(&bea)
        .json(json!({"public_name": "  Bea ", "share_stats": true}))
        .await;
    reply.assert_ok();
    let joined = reply.json();
    assert_eq!(joined["opted_in"], true);
    assert_eq!(joined["public_name"], "Bea");
    assert_eq!(joined["share_stats"], true);
    let code = joined["friend_code"].as_str().unwrap().to_owned();
    assert_eq!(code.len(), 8);

    // A new name keeps the friend code.
    let reply = app
        .put("/api/online")
        .token(&bea)
        .json(json!({"public_name": "Beatrice", "share_stats": false}))
        .await;
    assert_eq!(reply.json()["friend_code"], code.as_str());
    assert_eq!(reply.json()["share_stats"], false);

    let reply = app
        .put("/api/online")
        .token(&bea)
        .json(json!({"public_name": "", "share_stats": false}))
        .await;
    assert_eq!(reply.status().as_u16(), 400);

    let reply = app.delete("/api/online").token(&bea).await;
    reply.assert_ok();
    assert_eq!(reply.json()["opted_in"], false);

    // Only the admin handles the connection.
    assert_eq!(
        app.get("/api/admin/hub")
            .token(&bea)
            .await
            .status()
            .as_u16(),
        404
    );
    assert_eq!(
        app.delete("/api/admin/hub")
            .token(&bea)
            .await
            .status()
            .as_u16(),
        404
    );

    let reply = app.delete("/api/admin/hub").token(&admin).await;
    reply.assert_ok();
    assert_eq!(reply.json()["connected"], false);
    let reply = app.get("/api/online").token(&bea).await;
    assert_eq!(reply.json()["available"], false);
}

#[laravel::test]
async fn a_remote_hub_gets_signed_calls(app: Application) {
    let admin = register(&app, "admin@example.org").await;
    let http = client::fake()
        .with(
            "hub.example.org/api/hub/register",
            json!({"instance": 7, "challenge": "the-challenge"}),
        )
        .with(
            "hub.example.org/api/hub/verify",
            client::response()
                .status(400)
                .json(json!({"code": "domain_check_failed", "message": "no"})),
        )
        .with(
            "hub.example.org/api/hub/status",
            json!({"instance": 7, "domain": "home.example.org", "name": "Home",
                   "verified": false, "probation_until_ms": null, "ranked": false}),
        );
    let reply = app
        .put("/api/admin/hub")
        .token(&admin)
        .json(
            json!({"url": "https://hub.example.org/", "domain": "home.example.org",
                     "email": "admin@example.org", "name": "Home"}),
        )
        .await;
    reply.assert_ok();
    let body = reply.json();
    assert_eq!(body["connected"], true);
    assert_eq!(body["url"], "https://hub.example.org");
    assert_eq!(body["status"]["verified"], false);

    // The domain check reads the challenge here.
    let served = app.get("/.well-known/household-hub").await;
    served.assert_ok();
    assert_eq!(served.text(), "the-challenge");

    // The registration carried the public key, and the calls after it are
    // signed with the matching secret key.
    let public = std::cell::RefCell::new(String::new());
    http.assert_sent(|request| {
        if request.url().ends_with("/register") {
            *public.borrow_mut() = request.data()["public_key"].as_str().unwrap().to_owned();
            assert_eq!(request.data()["domain"], "home.example.org");
            true
        } else {
            false
        }
    });
    http.assert_sent(|request| {
        if !request.url().ends_with("/verify") {
            return false;
        }
        assert_eq!(request.header("x-hub-instance"), Some("7"));
        let time: u64 = request.header("x-hub-time").unwrap().parse().unwrap();
        signing::verify(
            &public.borrow(),
            "verify",
            time,
            request.header("x-hub-nonce").unwrap(),
            request.body(),
            request.header("x-hub-signature").unwrap(),
        )
    });

    // Running the check again passes the Hub's refusal on.
    let reply = app.post("/api/admin/hub/verify").token(&admin).await;
    assert_eq!(reply.status().as_u16(), 403);
    assert_eq!(reply.json()["code"], "domain_check_failed");
}

#[laravel::test]
async fn only_https_hubs(app: Application) {
    let admin = register(&app, "admin@example.org").await;
    let reply = app
        .put("/api/admin/hub")
        .token(&admin)
        .json(
            json!({"url": "http://hub.example.org", "domain": "home.example.org",
                     "email": "admin@example.org", "name": "Home"}),
        )
        .await;
    assert_eq!(reply.status().as_u16(), 400);
    // Being its own Hub needs HUB_ENABLED.
    let reply = app
        .put("/api/admin/hub")
        .token(&admin)
        .json(json!({"url": null, "name": "Home"}))
        .await;
    assert_eq!(reply.status().as_u16(), 409);
}
