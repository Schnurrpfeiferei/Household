use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn an_unknown_page_is_not_found(app: Application) {
    app.get("/nowhere").await.assert_status(404);
}

/// The API keeps its own error body next to the pages' error page.
#[laravel::test]
async fn an_unknown_api_path_answers_in_json(app: Application) {
    app.get("/api/nowhere")
        .await
        .assert_status(404)
        .assert_json(json!({"code": "not_found"}));
}

#[laravel::test]
async fn quests_need_a_session(app: Application) {
    for path in ["/api/quests", "/api/chests", "/api/creatures"] {
        app.get(path).await.assert_status(401);
    }
    app.post("/api/chests/1/open").await.assert_status(401);
}

/// Secrets have no route: nobody can read or write one over the API.
#[laravel::test]
async fn secrets_have_no_route(app: Application) {
    for path in ["/api/admin/secrets", "/api/admin/secrets/openrouter_token"] {
        app.get(path).await.assert_status(404);
        app.put(path)
            .json(json!({"value": "x"}))
            .await
            .assert_status(404);
    }
}
