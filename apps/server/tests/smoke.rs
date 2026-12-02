use laravel::testing::MakesHttpRequests;
use serde_json::json;

#[laravel::test]
async fn register_then_use_the_token() {
    let app = app::testing::create();
    let response = app
        .post("/api/register")
        .json(&json!({"email": "a@example.com", "password": "correct horse"}))
        .await;
    response.assert_ok();
    let token = response.json()["token"].as_str().unwrap().to_owned();
    app.get("/api/tasks")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();
    app.get("/api/tasks").await.assert_status(401).assert_json(json!({"code": "unauthorized"}));
    app.get("/health").await.assert_ok();
}
