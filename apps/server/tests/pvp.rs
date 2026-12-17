//! Async PvP at the Hub (#283), on a server connected to a Hub app, over the
//! REST API on the real application.

use laravel::Application;
use laravel::testing::prelude::*;

mod support;

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

/// Gives the person with `email` a creature at `level`.
async fn give(email: &str, species: &str, level: i32) {
    use laravel::db::sqlx::Postgres;
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(
            "INSERT INTO creatures (user_id, species, rarity, count, level)
             SELECT id, $2, 'common', 1, $3 FROM users WHERE email = $1
             ON CONFLICT (user_id, species) DO UPDATE SET level = EXCLUDED.level",
        )
        .bind(email)
        .bind(species)
        .bind(level)
        .statement()
        .await
        .unwrap();
}

/// The admin connects the server to the Hub; Ada and Bea opt in with a team.
async fn arena(app: &Application, hub: &support::TestHub) -> (String, String, String) {
    let admin = register(app, "admin@example.org").await;
    app.put("/api/admin/settings")
        .token(&admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    support::connect(app, hub, &admin).await;
    let ada = register(app, "ada@example.org").await;
    let bea = register(app, "bea@example.org").await;
    for (token, email, name) in [
        (&ada, "ada@example.org", "Ada"),
        (&bea, "bea@example.org", "Bea"),
    ] {
        app.put("/api/online")
            .token(token)
            .json(json!({"public_name": name, "share_stats": false}))
            .await
            .assert_ok();
        give(email, "mossling", 3).await;
        give(email, "wickling", 2).await;
    }
    (admin, ada, bea)
}

async fn set_team(app: &Application, token: &str, species: &[&str]) -> (u16, serde_json::Value) {
    let reply = app
        .put("/api/online/team")
        .token(token)
        .json(json!({"species": species}))
        .await;
    (reply.status().as_u16(), reply.json())
}

#[laravel::test(app = support::server)]
async fn a_duel_reads_the_same_from_both_sides(app: Application) {
    let hub = support::start_hub().await;
    let (_, ada, bea) = arena(&app, &hub).await;
    let (status, saved) = set_team(&app, &ada, &["mossling", "wickling"]).await;
    assert_eq!(status, 200, "{saved}");
    assert_eq!(saved["team"][0]["level"], 3);
    assert_eq!(saved["rating"], 1000);
    assert_eq!(saved["ranked"], true);
    // Nobody else has a team yet.
    assert_eq!(
        app.post("/api/online/duels")
            .token(&ada)
            .await
            .status()
            .as_u16(),
        404
    );
    assert_eq!(set_team(&app, &bea, &["wickling"]).await.0, 200);

    let reply = app.post("/api/online/duels").token(&ada).await;
    reply.assert_ok();
    let duel = reply.json();
    assert_eq!(duel["summary"]["opponent"], "Bea");
    assert_eq!(duel["summary"]["attacked"], true);
    assert_eq!(duel["summary"]["ranked"], true);
    assert_eq!(duel["you"].as_array().unwrap().len(), 2);
    assert_eq!(duel["foe"].as_array().unwrap().len(), 1);
    assert!(!duel["events"].as_array().unwrap().is_empty());
    let change = duel["summary"]["rating_change"].as_i64().unwrap();
    assert_eq!(duel["rating"].as_i64().unwrap(), 1000 + change);

    // Bea sees the same duel from her side.
    let id = duel["summary"]["id"].as_u64().unwrap();
    let reply = app.get(format!("/api/online/duels/{id}")).token(&bea).await;
    reply.assert_ok();
    let hers = reply.json();
    assert_eq!(hers["summary"]["attacked"], false);
    assert_eq!(hers["summary"]["opponent"], "Ada");
    assert_eq!(hers["summary"]["rating_change"].as_i64().unwrap(), -change);
    assert_eq!(hers["you"], duel["foe"]);
    assert_eq!(hers["foe"], duel["you"]);
    let flipped = |o: &serde_json::Value| match o.as_str().unwrap() {
        "won" => "lost",
        "lost" => "won",
        other => {
            if other == "draw" {
                "draw"
            } else {
                "?"
            }
        }
    };
    assert_eq!(
        hers["summary"]["outcome"],
        flipped(&duel["summary"]["outcome"])
    );
    let ada_events = duel["events"].as_array().unwrap();
    let bea_events = hers["events"].as_array().unwrap();
    assert_eq!(ada_events.len(), bea_events.len());
    for (a, b) in ada_events.iter().zip(bea_events) {
        assert_eq!(a["side"].as_u64().unwrap(), 1 - b["side"].as_u64().unwrap());
        assert_eq!(a["damage"], b["damage"]);
    }

    let arena = app.get("/api/online/arena").token(&bea).await.json();
    assert_eq!(arena["recent"][0]["id"].as_u64().unwrap(), id);
    assert_eq!(arena["duels_today"], 0);

    // The board ranks both, best first.
    let board = app
        .get("/api/online/leaderboards/pvp")
        .token(&ada)
        .await
        .json();
    assert_eq!(board["verified"], true);
    assert_eq!(board["top"].as_array().unwrap().len(), 2);
    assert_eq!(board["you"]["name"], "Ada");
    assert_eq!(board["you"]["value"].as_i64().unwrap(), 1000 + change);
    let instance = app
        .get("/api/online/leaderboards/pvp?scope=instance")
        .token(&ada)
        .await;
    instance.assert_ok();
    assert_eq!(instance.json()["scope"], "instance");
    assert_eq!(
        app.get("/api/online/leaderboards/nothing")
            .token(&ada)
            .await
            .status()
            .as_u16(),
        404
    );
}

#[laravel::test(app = support::server)]
async fn experience_that_grows_too_fast_is_refused(app: Application) {
    let hub = support::start_hub().await;
    let (_, ada, _) = arena(&app, &hub).await;
    assert_eq!(set_team(&app, &ada, &["mossling"]).await.0, 200);
    // Overnight, the database says the creature is at the cap.
    give("ada@example.org", "mossling", 30).await;
    let (status, body) = set_team(&app, &ada, &["mossling"]).await;
    assert_eq!(status, 422);
    assert_eq!(body["code"], "implausible");
    // The Hub flagged the server.
    assert_eq!(
        hub.number("SELECT flags::bigint FROM hub_instances").await,
        1
    );
    // The team the person does not own cannot be picked.
    assert_eq!(
        set_team(&app, &ada, &["emberfox_that_is_not_there"])
            .await
            .0,
        404
    );
    assert_eq!(set_team(&app, &ada, &[]).await.0, 400);
}

#[laravel::test(app = support::server)]
async fn ten_duels_a_day(app: Application) {
    let hub = support::start_hub().await;
    let (_, ada, bea) = arena(&app, &hub).await;
    set_team(&app, &ada, &["mossling"]).await;
    set_team(&app, &bea, &["mossling"]).await;
    for _ in 0..10 {
        app.post("/api/online/duels").token(&ada).await.assert_ok();
    }
    let reply = app.post("/api/online/duels").token(&ada).await;
    assert_eq!(reply.status().as_u16(), 429);
    assert_eq!(reply.json()["code"], "daily_limit");
    let arena = app.get("/api/online/arena").token(&ada).await.json();
    assert_eq!(arena["duels_today"], 10);
    let total = arena["wins"].as_u64().unwrap()
        + arena["losses"].as_u64().unwrap()
        + arena["draws"].as_u64().unwrap();
    assert_eq!(total, 10);
}

#[laravel::test(app = support::server)]
async fn only_people_who_opted_in_play(app: Application) {
    let hub = support::start_hub().await;
    let (_, _, _) = arena(&app, &hub).await;
    let cy = register(&app, "cy@example.org").await;
    give("cy@example.org", "mossling", 1).await;
    let (status, body) = set_team(&app, &cy, &["mossling"]).await;
    assert_eq!(status, 403);
    assert_eq!(body["code"], "not_opted_in");
    assert_eq!(
        app.get("/api/online/arena")
            .token(&cy)
            .await
            .status()
            .as_u16(),
        403
    );
}
