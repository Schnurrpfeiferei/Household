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
    app.get("/api/boosts").await.assert_status(401);
    for path in ["/api/boosts/preview", "/api/boosts/use"] {
        app.post(path).json(json!({})).await.assert_status(401);
    }
    app.get("/api/avatar").await.assert_status(401);
    for path in ["/api/avatar/look", "/api/avatar/worn"] {
        app.put(path).json(json!({})).await.assert_status(401);
    }
    app.put("/api/companion")
        .json(json!({"species": null}))
        .await
        .assert_status(401);
}

/// A log writer the test can read back.
#[derive(Clone, Default)]
struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
    type Writer = Self;
    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

async fn token_of(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn a_secret_never_leaves_the_server_in_an_answer_or_a_log(app: Application) {
    const SECRET: &str = "sk-live-0123456789-secret";
    const PATH: &str = "/api/admin/secrets/ai_key_parsing";
    let logs = Captured::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(logs.clone())
            .finish(),
    );

    // The first account is the admin; open registration lets a second sign up.
    let admin = token_of(&app, "ada@example.org").await;
    app.put("/api/admin/settings")
        .token(&admin)
        .json(json!({"registration": "open"}))
        .await
        .assert_ok();
    let other = token_of(&app, "bob@example.org").await;

    let saved = app
        .put(PATH)
        .token(&admin)
        .json(json!({"action": "replace", "value": SECRET}))
        .await;
    saved.assert_ok();
    assert_eq!(
        saved.json(),
        json!({"name": "ai_key_parsing", "status": "set"})
    );
    let listed = app.get("/api/admin/secrets").token(&admin).await;
    listed.assert_ok();
    assert_eq!(
        listed.json(),
        json!({"key_configured": true, "secrets": [
            {"name": "ai_key_parsing", "status": "set"},
            {"name": "ai_key_vision", "status": "not_set"},
            {"name": "ai_key_transcription", "status": "not_set"},
        ]})
    );

    // A refused request must not echo the secret either.
    for body in [
        json!({"action": "nonsense", "value": SECRET}),
        json!({"value": SECRET}),
    ] {
        let refused = app.put(PATH).token(&admin).json(body).await;
        refused.assert_status(400);
        assert!(!refused.text().contains(SECRET));
    }
    let too_long = app
        .put(PATH)
        .token(&admin)
        .json(json!({"action": "replace", "value": "x".repeat(9000)}))
        .await;
    too_long.assert_status(400);
    assert!(!too_long.text().contains("xxxxxxxx"));

    // Anyone else, signed in or not, gets the answer for a path that is not there.
    for token in [Some(other.as_str()), None] {
        for (method, path) in [("GET", "/api/admin/secrets"), ("PUT", PATH), ("POST", PATH)] {
            let mut request = match method {
                "GET" => app.get(path),
                "PUT" => app.put(path),
                _ => app.post(path),
            };
            if let Some(token) = token {
                request = request.token(token);
            }
            let answer = request
                .json(json!({"action": "replace", "value": SECRET}))
                .await;
            assert!(matches!(answer.status().as_u16(), 404 | 405), "{method}");
            assert!(!answer.text().contains(SECRET));
        }
    }

    // There is no way to read one back, not even for the admin.
    app.get(PATH).token(&admin).await.assert_status(404);

    // Removing works and the admin sees "not_set".
    let cleared = app
        .put(PATH)
        .token(&admin)
        .json(json!({"action": "clear"}))
        .await;
    cleared.assert_ok();
    assert_eq!(
        cleared.json(),
        json!({"name": "ai_key_parsing", "status": "not_set"})
    );

    let written = String::from_utf8_lossy(&logs.0.lock().unwrap()).into_owned();
    assert!(!written.is_empty(), "the log was not captured");
    assert!(!written.contains(SECRET), "a secret reached the log");
}
