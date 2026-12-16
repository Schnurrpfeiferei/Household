//! The world's pocket (#255) over the REST API, on the real application.

use laravel::testing::prelude::*;

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

async fn gather(
    app: &Application,
    token: &str,
    spot: &str,
    item: &str,
) -> (u16, serde_json::Value) {
    let reply = app
        .post("/api/world/gather")
        .token(token)
        .json(json!({"spot": spot, "item": item}))
        .await;
    (reply.status().as_u16(), reply.json())
}

fn count(pocket: &serde_json::Value, item: &str) -> u64 {
    pocket["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item"] == item)
        .map_or(0, |i| i["count"].as_u64().unwrap())
}

#[laravel::test]
async fn a_new_pocket_is_empty(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let reply = app.get("/api/world/pocket").token(&token).await;
    reply.assert_ok();
    let pocket = reply.json();
    assert_eq!(pocket["items"], json!([]));
    assert_eq!(pocket["gathered"], json!([]));
    assert_eq!(pocket["day"].as_str().unwrap().len(), 10);
}

#[laravel::test]
async fn a_spot_gives_once_a_day(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let (status, first) = gather(&app, &token, "fruit:3", "apple").await;
    assert_eq!(status, 200);
    assert_eq!(first["added"], true);
    assert_eq!(count(&first["pocket"], "apple"), 1);
    assert_eq!(first["pocket"]["gathered"], json!(["fruit:3"]));

    let (status, again) = gather(&app, &token, "fruit:3", "apple").await;
    assert_eq!(status, 200);
    assert_eq!(again["added"], false);
    assert_eq!(count(&again["pocket"], "apple"), 1);

    let (_, other) = gather(&app, &token, "fruit:4", "apple").await;
    assert_eq!(count(&other["pocket"], "apple"), 2);
}

#[laravel::test]
async fn an_item_must_fit_its_spot(app: Application) {
    let token = register(&app, "ada@example.org").await;
    assert_eq!(gather(&app, &token, "fruit:3", "trout").await.0, 400);
    assert_eq!(gather(&app, &token, "gold:1", "apple").await.0, 400);
    assert_eq!(gather(&app, &token, "fruit:1", "diamond").await.0, 400);
    assert_eq!(gather(&app, &token, "fish:pier:0", "sardine").await.0, 200);
}

#[laravel::test]
async fn a_pocket_is_per_person(app: Application) {
    let ada = register(&app, "ada@example.org").await;
    app.put("/api/admin/settings")
        .token(&ada)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    let bob = register(&app, "bob@example.org").await;
    gather(&app, &ada, "shell:1", "coral").await;
    let (_, bobs) = gather(&app, &bob, "shell:1", "coral").await;
    assert_eq!(bobs["added"], true);
    assert_eq!(count(&bobs["pocket"], "coral"), 1);
}

#[laravel::test]
async fn gathering_stops_at_the_daily_limit(app: Application) {
    let token = register(&app, "ada@example.org").await;
    for n in 0..app::world::DAILY_GATHERS {
        assert_eq!(
            gather(&app, &token, &format!("flower:{n}"), "flower_pink")
                .await
                .0,
            200
        );
    }
    assert_eq!(
        gather(&app, &token, "flower:last", "flower_pink").await.0,
        429
    );
}

#[laravel::test]
async fn gathering_needs_a_session(app: Application) {
    let reply = app
        .post("/api/world/gather")
        .json(json!({"spot": "fruit:1", "item": "apple"}))
        .await;
    assert_eq!(reply.status().as_u16(), 401);
}
