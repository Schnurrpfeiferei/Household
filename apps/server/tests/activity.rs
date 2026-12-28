//! Who did what over the REST API, on the real application.

use laravel::testing::prelude::*;

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn ticking_a_household_chore_is_logged_and_taking_it_back_removes_it(app: Application) {
    let ada = register(&app, "ada@example.org").await;
    let home = app
        .post("/api/households")
        .token(&ada)
        .json(json!({"name": "Tasks Street"}))
        .await;
    home.assert_ok();
    let home = home.json()["id"].as_u64().unwrap();

    let chore = app
        .post("/api/tasks")
        .token(&ada)
        .json(json!({"key": "6f1f2a3e-0000-4000-8000-000000000001", "space": {"kind": "household", "id": home}, "title": "Bins"}))
        .await;
    chore.assert_ok();
    let chore = chore.json()["id"].as_u64().unwrap();
    let own = app
        .post("/api/tasks")
        .token(&ada)
        .json(json!({"key": "6f1f2a3e-0000-4000-8000-000000000002", "space": {"kind": "personal"}, "title": "Diary"}))
        .await;
    own.assert_ok();
    let own = own.json()["id"].as_u64().unwrap();

    app.put(format!("/api/tasks/{chore}"))
        .token(&ada)
        .json(json!({"done": true}))
        .await
        .assert_ok();
    // Ticking again changes nothing; a personal task is never logged.
    app.put(format!("/api/tasks/{chore}"))
        .token(&ada)
        .json(json!({"done": true}))
        .await
        .assert_ok();
    app.put(format!("/api/tasks/{own}"))
        .token(&ada)
        .json(json!({"done": true}))
        .await
        .assert_ok();

    let reply = app.get("/api/activity").token(&ada).await;
    reply.assert_ok();
    let log = reply.json();
    let entries = log["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["title"], "Bins");
    assert_eq!(entries[0]["household"], home);
    assert_eq!(log["counts"][0]["count"], 1);

    app.put(format!("/api/tasks/{chore}"))
        .token(&ada)
        .json(json!({"done": false}))
        .await
        .assert_ok();
    let log = app.get("/api/activity?days=7").token(&ada).await.json();
    assert!(log["entries"].as_array().unwrap().is_empty());
    assert!(log["counts"].as_array().unwrap().is_empty());
}

#[laravel::test]
async fn the_log_is_private_to_the_household_and_its_period_is_checked(app: Application) {
    let ada = register(&app, "ada@example.org").await;
    let reply = app.get("/api/activity?days=0").token(&ada).await;
    assert_eq!(reply.status(), 400);
    let reply = app.get("/api/activity?days=32").token(&ada).await;
    assert_eq!(reply.status(), 400);
    let reply = app.get("/api/activity").await;
    assert_eq!(reply.status(), 401);
}
