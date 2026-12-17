//! Self-reported boards, household leagues and seasons at the Hub (#284), on
//! a server connected to a Hub app, over the REST API on the real application.

use laravel::Application;
use laravel::db::sqlx::Postgres;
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

async fn sql(statement: &str) {
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(laravel::db::sqlx::AssertSqlSafe(statement.to_owned()))
        .statement()
        .await
        .unwrap();
}

fn today() -> jiff::civil::Date {
    jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
}

fn monday(weeks_back: i64) -> String {
    let today = today();
    let back = i64::from(today.weekday().to_monday_zero_offset()) + 7 * weeks_back;
    today
        .checked_sub(jiff::Span::new().days(back))
        .unwrap()
        .to_string()
}

async fn join(app: &Application, token: &str, name: &str, share: bool) {
    app.put("/api/online")
        .token(token)
        .json(json!({"public_name": name, "share_stats": share}))
        .await
        .assert_ok();
}

/// Ada (sharing) and Bea (not sharing) on a server connected to a Hub app.
async fn setup(app: &Application, hub: &support::TestHub) -> (String, String) {
    let admin = register(app, "admin@example.org").await;
    app.put("/api/admin/settings")
        .token(&admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    support::connect(app, hub, &admin).await;
    let ada = register(app, "ada@example.org").await;
    let bea = register(app, "bea@example.org").await;
    join(app, &ada, "Ada", true).await;
    join(app, &bea, "Bea", false).await;
    (ada, bea)
}

/// `n` tasks done today for the person with `email`.
async fn tasks_done(email: &str, n: u32) {
    let day = today();
    for r in 0..n {
        sql(&format!(
            "INSERT INTO quest_events (user_id, day, kind, ref)
             SELECT id, '{day}', 'task_done', {r} FROM users WHERE email = '{email}'"
        ))
        .await;
    }
}

async fn board(app: &Application, token: &str, board: &str) -> serde_json::Value {
    let reply = app
        .get(format!("/api/online/leaderboards/{board}"))
        .token(token)
        .await;
    reply.assert_ok();
    reply.json()
}

#[laravel::test(app = support::server)]
async fn only_people_who_share_are_on_unverified_boards(app: Application) {
    let hub = support::start_hub().await;
    let (ada, bea) = setup(&app, &hub).await;
    tasks_done("ada@example.org", 3).await;
    tasks_done("bea@example.org", 5).await;
    let tasks = board(&app, &bea, "tasks_done").await;
    assert_eq!(tasks["verified"], false);
    assert_eq!(tasks["top"].as_array().unwrap().len(), 0);

    let tasks = board(&app, &ada, "tasks_done").await;
    assert_eq!(tasks["top"].as_array().unwrap().len(), 1);
    assert_eq!(tasks["you"]["name"], "Ada");
    assert_eq!(tasks["you"]["value"], 3);

    // Bea starts sharing and shows; Ada stops and is forgotten.
    join(&app, &bea, "Bea", true).await;
    let tasks = board(&app, &bea, "tasks_done").await;
    assert_eq!(tasks["top"][0]["name"], "Bea");
    assert_eq!(tasks["top"][1]["name"], "Ada");
    join(&app, &ada, "Ada", false).await;
    let tasks = board(&app, &bea, "tasks_done").await;
    assert_eq!(tasks["top"].as_array().unwrap().len(), 1);
}

#[laravel::test(app = support::server)]
async fn a_week_closes_and_households_move(app: Application) {
    let hub = support::start_hub().await;
    let (ada, _) = setup(&app, &hub).await;
    let reply = app
        .post("/api/households")
        .token(&ada)
        .json(json!({"name": "Private name"}))
        .await;
    reply.assert_ok();

    // This week: two daily quests done.
    let day = today();
    sql(&format!(
        "INSERT INTO quests (user_id, day, key, kind, goal, progress, chest, period)
         SELECT id, '{day}', k, 'task_done', 1, 1, 'wooden', 'day'
         FROM users, (VALUES ('a'), ('b')) AS q(k) WHERE email = 'ada@example.org'"
    ))
    .await;
    let league = app.get("/api/online/league").token(&ada).await;
    league.assert_ok();
    let league = league.json();
    assert_eq!(league["division"], 5);
    assert_eq!(league["group"][0]["name"], "Ada");
    assert_eq!(league["group"][0]["points"], 20);
    assert_eq!(league["group"][0]["you"], true);
    // The household's own name never leaves the instance.
    assert!(!league.to_string().contains("Private name"));

    // Last week Ada's household beat four others of the bottom division.
    let last = monday(1);
    hub.sql(&format!(
        "INSERT INTO hub_stats (player_id, week, tasks_done, meals_cooked, daily_quests,
           weekly_quests, household_id)
         SELECT p.id, '{last}', 0, 0, 7, 1, s.household_id FROM hub_players p
         JOIN hub_stats s ON s.player_id = p.id WHERE p.name = 'Ada'"
    ))
    .await;
    for n in 1..=4 {
        hub.sql(&format!(
            "WITH h AS (INSERT INTO hub_households (instance_id, local_id)
                        SELECT instance_id, 1000 + {n} FROM hub_players WHERE name = 'Ada'
                        RETURNING id, instance_id),
                  p AS (INSERT INTO hub_players (instance_id, local_user, name, friend_code, share_stats)
                        SELECT instance_id, 1000 + {n}, 'Other {n}', 'CODE000{n}', true FROM h
                        RETURNING id)
             INSERT INTO hub_stats (player_id, week, tasks_done, meals_cooked, daily_quests,
               weekly_quests, household_id)
             SELECT p.id, '{last}', 0, 0, {n}, 0, h.id FROM p, h"
        ))
        .await;
    }
    let league = app.get("/api/online/league").token(&ada).await.json();
    assert_eq!(league["division"], 4);
    assert_eq!(league["last"]["rank"], 1);
    assert_eq!(league["last"]["moved"], 1);
    assert_eq!(league["last"]["week"], last.as_str());

    // First place gave season points, once.
    let season = app.get("/api/online/season").token(&ada).await.json();
    assert_eq!(season["points"], 10);
    app.get("/api/online/league").token(&ada).await.assert_ok();
    let season = app.get("/api/online/season").token(&ada).await.json();
    assert_eq!(season["points"], 10);
}

#[laravel::test(app = support::server)]
async fn rewards_are_claimed_once_and_given_here(app: Application) {
    let hub = support::start_hub().await;
    let (ada, _) = setup(&app, &hub).await;
    let season = app.get("/api/online/season").token(&ada).await.json();
    let key = season["key"].as_str().unwrap().to_owned();
    assert!(key.contains("-Q"));
    assert_eq!(season["points"], 0);
    assert!(season["tiers"].as_array().unwrap().len() >= 5);

    // Not reached yet.
    let reply = app.post("/api/online/season/tiers/1").token(&ada).await;
    assert_eq!(reply.status().as_u16(), 409);

    hub.sql(&format!(
        "INSERT INTO hub_season_log (player_id, season, source, ref, points)
         SELECT id, '{key}', 'test', '1', 50 FROM hub_players WHERE name = 'Ada'"
    ))
    .await;
    let chests_before = app.get("/api/chests").token(&ada).await.json()["chests"]
        .as_array()
        .unwrap()
        .len();
    let reply = app.post("/api/online/season/tiers/1").token(&ada).await;
    reply.assert_ok();
    assert_eq!(reply.json(), json!({"kind": "chest", "key": "wooden"}));
    let chests = app.get("/api/chests").token(&ada).await.json();
    assert_eq!(
        chests["chests"].as_array().unwrap().len(),
        chests_before + 1
    );
    let again = app.post("/api/online/season/tiers/1").token(&ada).await;
    assert_eq!(again.status().as_u16(), 409);
    assert_eq!(again.json()["code"], "already_claimed");

    // A furniture piece lands in the house.
    let reply = app.post("/api/online/season/tiers/3").token(&ada).await;
    reply.assert_ok();
    assert_eq!(reply.json()["kind"], "piece");
    let house = app.get("/api/house").token(&ada).await.json();
    let lamps = house["owned"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["piece"] == "lamp_floor")
        .unwrap()["count"]
        .as_u64()
        .unwrap();
    assert_eq!(lamps, 2);
    let season = app.get("/api/online/season").token(&ada).await.json();
    assert_eq!(season["tiers"][0]["claimed"], true);
    assert_eq!(season["tiers"][1]["claimed"], false);
    assert_eq!(season["tiers"][2]["claimed"], true);
    let board = board(&app, &ada, "season").await;
    assert_eq!(board["you"]["value"], 50);
    assert_eq!(
        app.post("/api/online/season/tiers/99")
            .token(&ada)
            .await
            .status()
            .as_u16(),
        404
    );
}
