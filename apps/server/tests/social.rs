//! Friends, visits, likes, gifts and trades at the Hub (#285), on a server
//! that is its own Hub, over the REST API on the real application.

use laravel::Application;
use laravel::db::sqlx::Postgres;
use laravel::testing::prelude::*;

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

/// Puts `count` of `item` in the pocket of the person with `email`.
async fn pocket(email: &str, item: &str, count: i32) {
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(
            "INSERT INTO world_pocket (user_id, item, count) SELECT id, $2, $3 FROM users
             WHERE email = $1 ON CONFLICT (user_id, item) DO UPDATE SET count = EXCLUDED.count",
        )
        .bind(email)
        .bind(item)
        .bind(count)
        .statement()
        .await
        .unwrap();
}

async fn count_of(app: &Application, token: &str, item: &str) -> u64 {
    let pocket = app.get("/api/world/pocket").token(token).await.json();
    pocket["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item"] == item)
        .map_or(0, |i| i["count"].as_u64().unwrap())
}

struct People {
    ada: String,
    bea: String,
    cy: String,
    ada_id: u64,
    bea_id: u64,
}

/// Ada, Bea and Cy opt in on a server that is its own Hub; Ada and Bea
/// become friends.
async fn people(app: &Application) -> People {
    let admin = register(app, "admin@example.org").await;
    app.put("/api/admin/settings")
        .token(&admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    app.put("/api/admin/hub")
        .token(&admin)
        .json(json!({"url": null, "name": "Friends"}))
        .await
        .assert_ok();
    let mut tokens = Vec::new();
    let mut codes = Vec::new();
    for (email, name) in [
        ("ada@example.org", "Ada"),
        ("bea@example.org", "Bea"),
        ("cy@example.org", "Cy"),
    ] {
        let token = register(app, email).await;
        let joined = app
            .put("/api/online")
            .token(&token)
            .json(json!({"public_name": name, "share_stats": false}))
            .await;
        joined.assert_ok();
        codes.push(joined.json()["friend_code"].as_str().unwrap().to_owned());
        tokens.push(token);
    }
    let [ada, bea, cy] = <[String; 3]>::try_from(tokens).unwrap();

    let asked = app
        .post("/api/online/friends")
        .token(&ada)
        .json(json!({"code": codes[1].to_lowercase()}))
        .await;
    asked.assert_ok();
    assert_eq!(asked.json()["outgoing"][0]["name"], "Bea");
    let bea_list = app.get("/api/online/friends").token(&bea).await.json();
    assert_eq!(bea_list["incoming"][0]["name"], "Ada");
    let ada_id = bea_list["incoming"][0]["id"].as_u64().unwrap();
    let accepted = app
        .post("/api/online/friends")
        .token(&bea)
        .json(json!({"code": codes[0]}))
        .await
        .json();
    assert_eq!(accepted["friends"][0]["name"], "Ada");
    assert!(accepted["incoming"].as_array().unwrap().is_empty());
    let ada_list = app.get("/api/online/friends").token(&ada).await.json();
    let bea_id = ada_list["friends"][0]["id"].as_u64().unwrap();
    People {
        ada,
        bea,
        cy,
        ada_id,
        bea_id,
    }
}

#[laravel::test(app = own_hub)]
async fn friends_visit_and_like(app: Application) {
    let p = people(&app).await;
    // Ada shared her house when she opened her friends.
    let visit = app
        .get(format!("/api/online/friends/{}/visit", p.ada_id))
        .token(&p.bea)
        .await;
    visit.assert_ok();
    let visit = visit.json();
    assert_eq!(visit["friend"]["name"], "Ada");
    assert_eq!(visit["house"]["wallpaper"], "cream");
    assert_eq!(visit["likes"], 0);

    for _ in 0..2 {
        let liked = app
            .post(format!("/api/online/friends/{}/like", p.ada_id))
            .token(&p.bea)
            .await;
        liked.assert_ok();
        assert_eq!(liked.json()["likes"], 1);
        assert_eq!(liked.json()["liked_today"], true);
    }
    let inbox = app.get("/api/online/inbox").token(&p.ada).await.json();
    assert_eq!(inbox["likes_today"], 1);

    // Cy is no friend of Ada's.
    let reply = app
        .get(format!("/api/online/friends/{}/visit", p.ada_id))
        .token(&p.cy)
        .await;
    assert_eq!(reply.status().as_u16(), 403);
    assert_eq!(reply.json()["code"], "not_friends");

    let removed = app
        .delete(format!("/api/online/friends/{}", p.ada_id))
        .token(&p.bea)
        .await;
    removed.assert_ok();
    assert!(removed.json()["friends"].as_array().unwrap().is_empty());
    let reply = app
        .get(format!("/api/online/friends/{}/visit", p.bea_id))
        .token(&p.ada)
        .await;
    assert_eq!(reply.status().as_u16(), 403);
    let reply = app
        .post("/api/online/friends")
        .token(&p.ada)
        .json(json!({"code": "NOPE0000"}))
        .await;
    assert_eq!(reply.status().as_u16(), 404);

    // Cy asks Ada by code; Ada accepts by Cy's id, which only works once
    // Cy asked.
    let ada_code = app.get("/api/online").token(&p.ada).await.json()["friend_code"]
        .as_str()
        .unwrap()
        .to_owned();
    let cy_list = app
        .post("/api/online/friends")
        .token(&p.cy)
        .json(json!({"code": ada_code}))
        .await
        .json();
    assert_eq!(cy_list["outgoing"][0]["name"], "Ada");
    let ada_list = app.get("/api/online/friends").token(&p.ada).await.json();
    let cy_id = ada_list["incoming"][0]["id"].as_u64().unwrap();
    let accepted = app
        .post(format!("/api/online/friends/{cy_id}/accept"))
        .token(&p.ada)
        .await;
    accepted.assert_ok();
    assert_eq!(accepted.json()["friends"][0]["name"], "Cy");
    let unasked = app
        .post(format!("/api/online/friends/{}/accept", p.bea_id))
        .token(&p.ada)
        .await;
    assert_eq!(unasked.status().as_u16(), 404);
}

#[laravel::test(app = own_hub)]
async fn a_gift_is_given_once(app: Application) {
    let p = people(&app).await;
    pocket("ada@example.org", "wood", 5).await;
    let sent = app
        .post(format!("/api/online/friends/{}/gift", p.bea_id))
        .token(&p.ada)
        .json(json!({"item": "wood", "count": 3}))
        .await;
    sent.assert_ok();
    assert_eq!(count_of(&app, &p.ada, "wood").await, 2);

    // More than the pocket holds, and to someone who is no friend.
    let reply = app
        .post(format!("/api/online/friends/{}/gift", p.bea_id))
        .token(&p.ada)
        .json(json!({"item": "wood", "count": 3}))
        .await;
    assert_eq!(reply.status().as_u16(), 409);
    let cy_id = 999_999;
    let reply = app
        .post(format!("/api/online/friends/{cy_id}/gift"))
        .token(&p.ada)
        .json(json!({"item": "wood", "count": 1}))
        .await;
    assert_eq!(reply.status().as_u16(), 403);
    assert_eq!(count_of(&app, &p.ada, "wood").await, 2);

    let inbox = app.get("/api/online/inbox").token(&p.bea).await.json();
    let gift = &inbox["gifts"][0];
    assert_eq!(gift["from"]["name"], "Ada");
    assert_eq!(gift["count"], 3);
    let id = gift["id"].as_u64().unwrap();
    app.post(format!("/api/online/gifts/{id}/claim"))
        .token(&p.bea)
        .await
        .assert_ok();
    assert_eq!(count_of(&app, &p.bea, "wood").await, 3);
    let again = app
        .post(format!("/api/online/gifts/{id}/claim"))
        .token(&p.bea)
        .await;
    assert_eq!(again.status().as_u16(), 409);
    assert_eq!(count_of(&app, &p.bea, "wood").await, 3);
}

#[laravel::test(app = own_hub)]
async fn a_trade_completes_for_both_or_neither(app: Application) {
    let p = people(&app).await;
    pocket("ada@example.org", "wood", 4).await;
    pocket("bea@example.org", "stone", 1).await;
    let offer = |bea: u64| {
        json!({"friend": bea, "give": {"kind": "item", "key": "wood", "count": 2},
               "want": {"kind": "item", "key": "stone", "count": 1}})
    };

    // Accepted: both sides get theirs, the offerer when claiming.
    let trade = app
        .post("/api/online/trades")
        .token(&p.ada)
        .json(offer(p.bea_id))
        .await;
    trade.assert_ok();
    let id = trade.json()["id"].as_u64().unwrap();
    assert_eq!(count_of(&app, &p.ada, "wood").await, 2);
    let inbox = app.get("/api/online/inbox").token(&p.bea).await.json();
    assert_eq!(inbox["trades"][0]["mine"], false);
    let accepted = app
        .post(format!("/api/online/trades/{id}"))
        .token(&p.bea)
        .json(json!({"action": "accept"}))
        .await;
    accepted.assert_ok();
    assert_eq!(accepted.json()["status"], "done");
    assert_eq!(count_of(&app, &p.bea, "stone").await, 0);
    assert_eq!(count_of(&app, &p.bea, "wood").await, 2);
    // Accepting twice changes nothing.
    let again = app
        .post(format!("/api/online/trades/{id}"))
        .token(&p.bea)
        .json(json!({"action": "accept"}))
        .await;
    assert_eq!(again.status().as_u16(), 404);
    app.post(format!("/api/online/trades/{id}/claim"))
        .token(&p.ada)
        .await
        .assert_ok();
    assert_eq!(count_of(&app, &p.ada, "stone").await, 1);
    let again = app
        .post(format!("/api/online/trades/{id}/claim"))
        .token(&p.ada)
        .await;
    assert_eq!(again.status().as_u16(), 409);

    // Declined: Ada gets her wood back by claiming.
    let id = app
        .post("/api/online/trades")
        .token(&p.ada)
        .json(offer(p.bea_id))
        .await
        .json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(count_of(&app, &p.ada, "wood").await, 0);
    app.post(format!("/api/online/trades/{id}"))
        .token(&p.bea)
        .json(json!({"action": "decline"}))
        .await
        .assert_ok();
    app.post(format!("/api/online/trades/{id}/claim"))
        .token(&p.ada)
        .await
        .assert_ok();
    assert_eq!(count_of(&app, &p.ada, "wood").await, 2);

    // Cancelled: back at once. Bea can no longer accept.
    let id = app
        .post("/api/online/trades")
        .token(&p.ada)
        .json(offer(p.bea_id))
        .await
        .json()["id"]
        .as_u64()
        .unwrap();
    app.post(format!("/api/online/trades/{id}"))
        .token(&p.ada)
        .json(json!({"action": "cancel"}))
        .await
        .assert_ok();
    assert_eq!(count_of(&app, &p.ada, "wood").await, 2);
    pocket("bea@example.org", "stone", 1).await;
    let reply = app
        .post(format!("/api/online/trades/{id}"))
        .token(&p.bea)
        .json(json!({"action": "accept"}))
        .await;
    assert_eq!(reply.status().as_u16(), 404);
    assert_eq!(count_of(&app, &p.bea, "stone").await, 1);

    // Only what exists can be traded, and only with friends.
    let reply = app
        .post("/api/online/trades")
        .token(&p.ada)
        .json(
            json!({"friend": p.bea_id, "give": {"kind": "item", "key": "gold_bar", "count": 1},
                     "want": {"kind": "item", "key": "stone", "count": 1}}),
        )
        .await;
    assert_eq!(reply.status().as_u16(), 400);
    let reply = app
        .post("/api/online/trades")
        .token(&p.cy)
        .json(offer(p.ada_id))
        .await;
    assert_eq!(reply.status().as_u16(), 409);
}
