//! Global events, the ghost raid and the recipe exchange at the Hub (#286),
//! on a server that is its own Hub, over the REST API on the real
//! application.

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

async fn sql(text: &'static str, email: &str) {
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(text)
        .bind(email)
        .statement()
        .await
        .unwrap();
}

async fn chests_of(app: &Application, token: &str) -> usize {
    let reply = app.get("/api/chests").token(token).await;
    reply.assert_ok();
    reply.json()["chests"].as_array().unwrap().len()
}

/// Saves a recipe and cooks it to the end, which counts a meal cooked.
async fn cook(app: &Application, token: &str, n: u32) {
    let saved = app
        .post("/api/recipes")
        .token(token)
        .json(json!({
            "key": format!("6f1c1c40-0000-4000-8000-0000000001{n:02}"),
            "space": {"kind": "personal"},
            "title": format!("Dish {n}"),
            "ingredient_groups": [],
            "step_groups": [{"steps": ["Cook it."]}],
            "tags": []
        }))
        .await;
    saved.assert_ok();
    let id = saved.json()["id"].as_u64().unwrap();
    app.post(format!("/api/recipes/{id}/cooked"))
        .token(token)
        .await
        .assert_status(204);
}

fn today() -> jiff::civil::Date {
    jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
}

fn this_monday() -> String {
    let day = today();
    let back = i64::from(day.weekday().to_monday_zero_offset());
    day.checked_sub(jiff::Span::new().days(back))
        .unwrap()
        .to_string()
}

/// The admin connects the server to itself; Ada and Bea opt in, sharing
/// their numbers.
async fn hub(app: &Application) -> (String, String, String) {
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
    let ada = register(app, "ada@example.org").await;
    let bea = register(app, "bea@example.org").await;
    for (token, name) in [(&ada, "Ada"), (&bea, "Bea")] {
        app.put("/api/online")
            .token(token)
            .json(json!({"public_name": name, "share_stats": true}))
            .await
            .assert_ok();
    }
    (admin, ada, bea)
}

#[laravel::test(app = own_hub)]
async fn everyone_meets_an_event_goal_together(app: Application) {
    let (admin, ada, bea) = hub(&app).await;
    let reward = json!({"kind": "chest", "key": "wooden"});
    // Only the Hub admin sets events (others get 404), and only sensible ones.
    app.post("/api/admin/hub/events")
        .token(&ada)
        .json(
            json!({"title": "Cook-off", "metric": "meals_cooked", "goal": 3,
                     "starts_on": this_monday(), "weeks": 1, "reward": reward}),
        )
        .await
        .assert_status(404);
    app.post("/api/admin/hub/events")
        .token(&admin)
        .json(
            json!({"title": "Cook-off", "metric": "meals_cooked", "goal": 3,
                     "starts_on": this_monday(), "weeks": 9, "reward": reward}),
        )
        .await
        .assert_status(400);
    let created = app
        .post("/api/admin/hub/events")
        .token(&admin)
        .json(
            json!({"title": "Cook-off", "metric": "meals_cooked", "goal": 3,
                     "starts_on": this_monday(), "weeks": 1, "reward": reward}),
        )
        .await;
    created.assert_ok();
    let id = created.json()["id"].as_u64().unwrap();

    // Ada cooks twice and Bea once this week; opening events reports it.
    for (token, n) in [(&ada, 1), (&ada, 2), (&bea, 3)] {
        cook(&app, token, n).await;
    }
    app.get("/api/online/events").token(&ada).await.assert_ok();
    let events = app.get("/api/online/events").token(&bea).await;
    events.assert_ok();
    let event = &events.json()["events"][0];
    assert_eq!(event["title"], "Cook-off");
    assert_eq!(event["yours"], 1);
    assert_eq!(event["progress"], 3);

    let before = chests_of(&app, &bea).await;
    let claimed = app
        .post(format!("/api/online/events/{id}/claim"))
        .token(&bea)
        .await;
    claimed.assert_ok();
    assert_eq!(claimed.json()["key"], "wooden");
    assert_eq!(chests_of(&app, &bea).await, before + 1);
    let again = app
        .post(format!("/api/online/events/{id}/claim"))
        .token(&bea)
        .await;
    assert_eq!(again.json()["code"], "already_claimed");
}

#[laravel::test(app = own_hub)]
async fn a_raid_boss_takes_one_hit_a_day_from_each(app: Application) {
    let (admin, ada, bea) = hub(&app).await;
    for email in ["ada@example.org", "bea@example.org"] {
        sql(
            "INSERT INTO creatures (user_id, species, rarity, count, level)
             SELECT id, 'mossling', 'common', 1, 5 FROM users WHERE email = $1",
            email,
        )
        .await;
    }
    for token in [&ada, &bea] {
        app.put("/api/online/team")
            .token(token)
            .json(json!({"species": ["mossling"]}))
            .await
            .assert_ok();
    }
    let none = app.get("/api/online/raid").token(&ada).await.json();
    assert!(none["raid"].is_null());

    let ends = today()
        .checked_add(jiff::Span::new().days(7))
        .unwrap()
        .to_string();
    let raid = app
        .post("/api/admin/hub/raids")
        .token(&admin)
        .json(
            json!({"title": "The grey ghost", "species": "mossling", "level": 5,
                     "health": 1_000_000, "ends_on": ends,
                     "reward": {"kind": "chest", "key": "silver"}}),
        )
        .await;
    raid.assert_ok();
    let id = raid.json()["id"].as_u64().unwrap();
    // One raid at a time.
    app.post("/api/admin/hub/raids")
        .token(&admin)
        .json(
            json!({"title": "Another", "species": "mossling", "level": 30,
                     "health": 10, "ends_on": ends,
                     "reward": {"kind": "chest", "key": "silver"}}),
        )
        .await
        .assert_status(400);

    let hit = app.post("/api/online/raid/attack").token(&ada).await;
    hit.assert_ok();
    let hit = hit.json();
    let damage = hit["damage"].as_u64().unwrap();
    assert!(damage > 0);
    assert_eq!(hit["foe"][0]["boss"], true);
    assert_eq!(hit["raid"]["remaining"], 1_000_000 - damage);
    assert_eq!(hit["raid"]["hit_today"], true);
    let again = app.post("/api/online/raid/attack").token(&ada).await;
    assert_eq!(again.json()["code"], "daily_limit");

    // The boss is not down yet, so nobody can claim.
    let early = app
        .post(format!("/api/online/raid/{id}/claim"))
        .token(&ada)
        .await;
    early.assert_status(400);

    // Damage is a verified board; the server is its own Hub, so it ranks.
    let board = app
        .get("/api/online/leaderboards/raid")
        .token(&bea)
        .await
        .json();
    assert_eq!(board["verified"], true);
    assert_eq!(board["top"][0]["name"], "Ada");
    assert_eq!(board["top"][0]["value"], damage);

    // Bea lands the last hit on a nearly beaten boss.
    sql("UPDATE hub_raids SET remaining = 1 WHERE title <> $1", "").await;
    let last = app.post("/api/online/raid/attack").token(&bea).await.json();
    assert_eq!(last["damage"], 1);
    assert_eq!(last["raid"]["remaining"], 0);
    for token in [&ada, &bea] {
        let before = chests_of(&app, token).await;
        app.post(format!("/api/online/raid/{id}/claim"))
            .token(token)
            .await
            .assert_ok();
        assert_eq!(chests_of(&app, token).await, before + 1);
    }
}

#[laravel::test(app = own_hub)]
async fn a_shared_recipe_is_copied_and_cooked(app: Application) {
    let (_, ada, bea) = hub(&app).await;
    let mine = app
        .post("/api/recipes")
        .token(&ada)
        .json(json!({
            "key": "6f1c1c40-0000-4000-8000-000000000001",
            "space": {"kind": "personal"},
            "title": "Lentil soup",
            "ingredient_groups": [{"ingredients": [{"name": "Lentils"}]}],
            "step_groups": [{"steps": ["Cook them."]}],
            "tags": ["soup"]
        }))
        .await;
    mine.assert_ok();
    let mine = mine.json()["id"].as_u64().unwrap();
    let shared = app
        .post("/api/online/recipes")
        .token(&ada)
        .json(json!({"recipe": mine}))
        .await;
    shared.assert_ok();
    assert_eq!(shared.json()["author"], "Ada");
    assert_eq!(shared.json()["mine"], true);
    let hub_id = shared.json()["id"].as_u64().unwrap();

    let found = app
        .get("/api/online/recipes?search=lentil")
        .token(&bea)
        .await
        .json();
    assert_eq!(found["recipes"][0]["title"], "Lentil soup");
    assert_eq!(found["recipes"][0]["mine"], false);
    let nothing = app
        .get("/api/online/recipes?search=cake")
        .token(&bea)
        .await
        .json();
    assert!(nothing["recipes"].as_array().unwrap().is_empty());

    let copy = app
        .post(format!("/api/online/recipes/{hub_id}/copy"))
        .token(&bea)
        .json(json!({"key": "6f1c1c40-0000-4000-8000-000000000002",
                     "space": {"kind": "personal"}}))
        .await;
    copy.assert_ok();
    assert_eq!(copy.json()["title"], "Lentil soup");
    let copy = copy.json()["id"].as_u64().unwrap();

    // Cooking the copy counts once for Ada's recipe; her own cooking, never.
    for _ in 0..2 {
        app.post(format!("/api/recipes/{copy}/cooked"))
            .token(&bea)
            .await
            .assert_status(204);
    }
    app.post(format!("/api/recipes/{mine}/cooked"))
        .token(&ada)
        .await
        .assert_status(204);
    let one = app
        .get(format!("/api/online/recipes/{hub_id}"))
        .token(&ada)
        .await
        .json();
    assert_eq!(one["summary"]["cooks"], 1);
    assert_eq!(one["recipe"]["step_groups"][0]["steps"][0], "Cook them.");
    let season = app.get("/api/online/season").token(&ada).await.json();
    assert_eq!(season["points"], 2);
}
