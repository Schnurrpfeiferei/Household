//! Dungeons and battles (#259) over the REST API, on the real application.

use laravel::testing::prelude::*;

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

/// The first account is the admin; a second one signs up with open registration.
async fn admin_and_member(app: &Application) -> (String, String) {
    let admin = register(app, "ada@example.org").await;
    app.put("/api/admin/settings")
        .token(&admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    let member = register(app, "bob@example.org").await;
    (admin, member)
}

/// Gives the person with `email` a creature at `level`, as quests would over time.
async fn give(email: &str, species: &str, level: i32) {
    use laravel::db::sqlx::Postgres;
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(
            "INSERT INTO creatures (user_id, species, rarity, count, level)
             SELECT id, $2, 'common', 1, $3 FROM users WHERE email = $1",
        )
        .bind(email)
        .bind(species)
        .bind(level)
        .statement()
        .await
        .unwrap();
}

async fn dungeons(app: &Application, token: &str) -> serde_json::Value {
    let reply = app.get("/api/dungeons").token(token).await;
    reply.assert_ok();
    reply.json()
}

async fn start(
    app: &Application,
    token: &str,
    dungeon: &str,
    floor: u32,
    team: &[&str],
) -> (u16, serde_json::Value) {
    let reply = app
        .post("/api/battles")
        .token(token)
        .json(json!({"dungeon": dungeon, "floor": floor, "team": team}))
        .await;
    (reply.status().as_u16(), reply.json())
}

/// Strikes until the battle ends, sending every turn twice: the second answer
/// is the same as the first.
async fn fight(app: &Application, token: &str, battle: &serde_json::Value) -> serde_json::Value {
    let id = battle["id"].as_u64().unwrap();
    let mut now = battle.clone();
    while now["outcome"].is_null() {
        let turn = now["turn"].as_u64().unwrap();
        let body = json!({"turn": turn, "action": {"kind": "strike"}});
        let first = app
            .post(format!("/api/battles/{id}/turn"))
            .token(token)
            .json(body.clone())
            .await;
        first.assert_ok();
        let again = app
            .post(format!("/api/battles/{id}/turn"))
            .token(token)
            .json(body)
            .await;
        again.assert_ok();
        assert_eq!(first.json(), again.json(), "a repeated turn is played once");
        now = first.json();
        assert_eq!(now["turn"].as_u64().unwrap(), turn + 1);
    }
    now
}

#[laravel::test]
async fn dungeons_open_in_order_and_ask_for_levels(app: Application) {
    let (_, bob) = admin_and_member(&app).await;
    let bob_email = "bob@example.org";

    // Without creatures, even the first dungeon waits for one.
    let list = dungeons(&app, &bob).await;
    assert_eq!(list["team_size"], 3);
    assert!(list["battle"].is_null());
    let all = list["dungeons"].as_array().unwrap();
    assert_eq!(all.len(), 5);
    assert_eq!(all[0]["key"], "mossy_burrow");
    assert_eq!(all[0]["locked"], "level");
    assert_eq!(all[1]["locked"], "previous");
    assert_eq!(all[0]["floors"][0]["foes"][0]["species"], "mossling");
    assert_eq!(all[0]["floors"][2]["foes"][1]["boss"], true);

    give(bob_email, "wickling", 20).await;
    give(bob_email, "pebblet", 1).await;
    assert!(dungeons(&app, &bob).await["dungeons"][0]["locked"].is_null());

    // Not yet: the next dungeon, a floor ahead, a creature not owned, a bad team.
    for (dungeon, floor, team, status, code) in [
        ("tide_cave", 1, vec!["wickling"], 400, "dungeon_locked"),
        ("mossy_burrow", 2, vec!["wickling"], 400, "dungeon_locked"),
        ("mossy_burrow", 1, vec!["kettlefox"], 404, "not_found"),
        ("mossy_burrow", 9, vec!["wickling"], 404, "not_found"),
        ("nowhere", 1, vec!["wickling"], 404, "not_found"),
        ("mossy_burrow", 1, vec![], 400, "bad_request"),
        (
            "mossy_burrow",
            1,
            vec!["wickling", "wickling"],
            400,
            "bad_request",
        ),
    ] {
        let (got, body) = start(&app, &bob, dungeon, floor, &team).await;
        assert_eq!(
            (got, body["code"].as_str().unwrap()),
            (status, code),
            "{dungeon} {floor} {team:?}"
        );
    }

    // The first floor, won: one chest, and the next floor opens.
    let (status, battle) = start(&app, &bob, "mossy_burrow", 1, &["wickling"]).await;
    assert_eq!(status, 200, "{battle}");
    assert_eq!(battle["kind"], "dungeon");
    assert_eq!(battle["turn"], 0);
    assert_eq!(battle["you"]["fighters"][0]["species"], "wickling");
    assert_eq!(battle["you"]["fighters"][0]["level"], 20);
    assert_eq!(battle["foe"]["fighters"][0]["species"], "mossling");
    assert!(battle["foe"].get("seed").is_none() && battle.get("seed").is_none());
    assert_eq!(dungeons(&app, &bob).await["battle"], battle["id"]);
    let id = battle["id"].as_u64().unwrap();

    // Someone else cannot see or play it.
    let other = register(&app, "cy@example.org").await;
    let peek = app.get(format!("/api/battles/{id}")).token(&other).await;
    assert_eq!(peek.status().as_u16(), 404);

    // A turn that is not the next one is refused.
    let stale = app
        .post(format!("/api/battles/{id}/turn"))
        .token(&bob)
        .json(json!({"turn": 5, "action": {"kind": "strike"}}))
        .await;
    assert_eq!(stale.status().as_u16(), 409);
    assert_eq!(stale.json()["code"], "stale_turn");
    // A heart move without focus is not allowed.
    let early = app
        .post(format!("/api/battles/{id}/turn"))
        .token(&bob)
        .json(json!({"turn": 0, "action": {"kind": "heart"}}))
        .await;
    assert_eq!(early.status().as_u16(), 400);

    let won = fight(&app, &bob, &battle).await;
    assert_eq!(won["outcome"], "won");
    assert_eq!(won["reward"]["key"], "boost");
    let chest = won["reward"]["chest"].as_u64().unwrap();
    let chests = app.get("/api/chests").token(&bob).await.json();
    assert!(
        chests["chests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == chest)
    );
    let list = dungeons(&app, &bob).await;
    assert_eq!(list["dungeons"][0]["cleared"], 1);
    assert_eq!(list["dungeons"][0]["floors"][0]["cleared"], true);
    assert!(list["battle"].is_null());

    // A finished battle takes no more turns.
    let after = app
        .post(format!("/api/battles/{id}/turn"))
        .token(&bob)
        .json(json!({"turn": won["turn"], "action": {"kind": "strike"}}))
        .await;
    assert_eq!(after.status().as_u16(), 409);

    // Winning the floor again gives nothing.
    let (_, again) = start(&app, &bob, "mossy_burrow", 1, &["wickling"]).await;
    let again = fight(&app, &bob, &again).await;
    assert_eq!(again["outcome"], "won");
    assert!(again["reward"].is_null());

    // Clear the rest; the boss gives a creature chest and opens the next dungeon.
    for floor in [2, 3] {
        let (_, b) = start(&app, &bob, "mossy_burrow", floor, &["wickling"]).await;
        assert_eq!(fight(&app, &bob, &b).await["outcome"], "won");
    }
    let list = dungeons(&app, &bob).await;
    assert_eq!(list["dungeons"][0]["cleared"], 3);
    assert!(list["dungeons"][1]["locked"].is_null());

    // Every creature on the team must reach the dungeon's level.
    let (status, body) = start(&app, &bob, "tide_cave", 1, &["wickling", "pebblet"]).await;
    assert_eq!(
        (status, body["code"].as_str().unwrap()),
        (400, "dungeon_locked")
    );

    // A new battle counts the open one as fled; fleeing ends one.
    let (_, first) = start(&app, &bob, "tide_cave", 1, &["wickling"]).await;
    let (_, second) = start(&app, &bob, "tide_cave", 1, &["wickling"]).await;
    let first_now = app
        .get(format!("/api/battles/{}", first["id"]))
        .token(&bob)
        .await
        .json();
    assert_eq!(first_now["outcome"], "fled");
    let fled = app
        .post(format!("/api/battles/{}/flee", second["id"]))
        .token(&bob)
        .await;
    fled.assert_ok();
    assert_eq!(fled.json()["outcome"], "fled");
    assert!(dungeons(&app, &bob).await["battle"].is_null());
}
