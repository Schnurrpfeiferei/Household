//! Importing a recipe from a web page (#26), through the real application: the
//! admin's AI settings, the jobs, the page loader and the AI call, which is
//! faked. Pages are served from this machine; `IMPORT_ALLOW_LOOPBACK` is on
//! for tests, and a private network address is refused all the same.

use laravel::http::client;
use laravel::testing::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const KEY: &str = "sk-or-v1-0123456789-secret-key";

/// A tiny web server: each connection gets the next canned response.
async fn serve(responses: Vec<String>) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for response in responses {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0u8; 4096];
            let _ = socket.read(&mut buffer).await;
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    addr
}

fn page(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn redirect(to: &str) -> String {
    format!(
        "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
}

const COMPLETE: &str = r#"<html><head><script type="application/ld+json">
{"@context":"https://schema.org","@type":"Recipe","name":"Pancakes","recipeYield":"4",
 "prepTime":"PT10M","cookTime":"PT20M","recipeCategory":"Dessert",
 "recipeIngredient":["200 g flour","2 eggs","a pinch of salt"],
 "recipeInstructions":[{"@type":"HowToStep","text":"Mix."},{"@type":"HowToStep","text":"Fry."}]}
</script></head><body>Pancakes</body></html>"#;

const PLAIN: &str = "<html><body><h1>Grandma's soup</h1><p>Boil 1 liter of water with 2 carrots for 20 minutes.</p></body></html>";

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

async fn start(app: &Application, token: &str, url: &str) -> u64 {
    let reply = app
        .post("/api/imports")
        .token(token)
        .json(json!({"kind": "recipe_url", "url": url, "language": "de"}))
        .await;
    reply.assert_ok();
    assert_eq!(reply.json()["status"], "queued");
    reply.json()["id"].as_u64().unwrap()
}

async fn finished(app: &Application, token: &str, id: u64) -> serde_json::Value {
    app.tick("run-imports").await.unwrap();
    let reply = app.get(format!("/api/imports/{id}")).token(token).await;
    reply.assert_ok();
    reply.json()
}

async fn set_up_ai(app: &Application, admin: &str) {
    app.put("/api/admin/ai/parsing")
        .token(admin)
        .json(json!({"provider": "openrouter"}))
        .await
        .assert_ok();
    app.put("/api/admin/secrets/ai_key_parsing")
        .token(admin)
        .json(json!({"action": "replace", "value": KEY}))
        .await
        .assert_ok();
}

fn chat_reply(answer: serde_json::Value) -> serde_json::Value {
    json!({"choices": [{"message": {"role": "assistant", "content": answer.to_string()}}]})
}

#[laravel::test]
async fn a_page_with_complete_data_imports_without_an_ai(app: Application) {
    let (_, member) = admin_and_member(&app).await;
    let http = client::fake();
    let addr = serve(vec![page(COMPLETE)]).await;
    let id = start(&app, &member, &format!("http://{addr}/pancakes")).await;

    let job = finished(&app, &member, id).await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["step"], "done");
    assert_eq!(job["draft"]["ai_used"], false);
    let recipe = &job["draft"]["recipe"];
    assert_eq!(recipe["title"], "Pancakes");
    assert_eq!(recipe["servings"], 4);
    assert_eq!(
        (
            recipe["prep_minutes"].as_u64(),
            recipe["cook_minutes"].as_u64()
        ),
        (Some(10), Some(20))
    );
    assert_eq!(recipe["tags"], json!(["dessert"]));
    let ingredients = &recipe["ingredient_groups"][0]["ingredients"];
    assert_eq!(
        ingredients[0],
        json!({"name": "flour", "amount": 200.0, "unit": "g"})
    );
    // Nothing is guessed: no amount for "a pinch of salt".
    assert!(ingredients[2].get("amount").is_none());
    assert!(recipe["source"].as_str().unwrap().ends_with("/pancakes"));
    assert!(recipe.get("nutrition").is_none());
    http.assert_nothing_sent();

    // Nothing is saved before the person confirms.
    let saved = app.get("/api/recipes").token(&member).await;
    saved.assert_ok();
    assert_eq!(saved.json()["recipes"], json!([]));
}

#[laravel::test]
async fn a_page_that_needs_an_ai_says_so_without_a_key(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    let http = client::fake();
    let addr = serve(vec![page(PLAIN), page(PLAIN), page(PLAIN)]).await;

    // No AI set up at all.
    let id = start(&app, &member, &format!("http://{addr}/soup")).await;
    let job = finished(&app, &member, id).await;
    assert_eq!(
        (job["status"].as_str(), job["failure"].as_str()),
        (Some("failed"), Some("ai_not_set_up"))
    );

    // A provider that needs a key, without one.
    app.put("/api/admin/ai/parsing")
        .token(&admin)
        .json(json!({"provider": "openrouter"}))
        .await
        .assert_ok();
    let id = start(&app, &member, &format!("http://{addr}/soup")).await;
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "ai_not_set_up"
    );

    // A custom provider without an address or model is not set up either.
    app.put("/api/admin/ai/parsing")
        .token(&admin)
        .json(json!({"provider": "custom"}))
        .await
        .assert_ok();
    let id = start(&app, &member, &format!("http://{addr}/soup")).await;
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "ai_not_set_up"
    );
    http.assert_nothing_sent();
}

#[laravel::test]
async fn an_ai_reads_a_page_and_the_nutrition_is_marked_as_an_estimate(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "title": "Omas Suppe", "servings": 2, "cook_minutes": 20,
            "ingredients": [
                {"name": "Wasser", "amount": 1, "unit": "liter"},
                {"name": "Möhren", "amount": 2, "unit": null},
                {"name": "Salz", "amount": null, "unit": null}
            ],
            "steps": ["Wasser mit den Möhren 20 Minuten kochen."],
            "tags": ["soup", "invented"],
            "nutrition": {"calories": 90, "protein": 2}
        })),
    );
    let addr = serve(vec![page(PLAIN)]).await;
    let id = start(&app, &member, &format!("http://{addr}/soup")).await;

    let job = finished(&app, &member, id).await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["draft"]["ai_used"], true);
    let recipe = &job["draft"]["recipe"];
    assert_eq!(recipe["title"], "Omas Suppe");
    assert_eq!(recipe["tags"], json!(["soup"]));
    assert_eq!(recipe["nutrition"]["estimated"], true);
    assert_eq!(recipe["nutrition"]["calories"], 90.0);
    let ingredients = &recipe["ingredient_groups"][0]["ingredients"];
    assert_eq!(ingredients[0]["unit"], "l");
    assert!(ingredients[2].get("amount").is_none());

    // The key went to the provider in a header, with the default model and
    // the app's language, and into no body.
    http.assert_sent(|request| {
        request.url() == "https://openrouter.ai/api/v1/chat/completions"
            && request.has_header("authorization", &format!("Bearer {KEY}"))
            && request.data()["model"] == "openai/gpt-4o-mini"
            && request.data()["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("\"de\"")
            && request.data()["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("Boil 1 liter")
            && !String::from_utf8_lossy(request.body()).contains(KEY)
    });
}

#[laravel::test]
async fn the_page_data_wins_and_an_ai_fills_only_what_is_missing(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let partial = r#"<script type="application/ld+json">{"@type":"Recipe","name":"Stew","prepTime":"PT15M",
        "recipeCategory":"Main","recipeIngredient":["500 g beef"],"nutrition":{"calories":"400 kcal"}}</script>
        <p>Brown the beef, then simmer for two hours.</p>"#;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "title": "Different title", "prep_minutes": 99, "cook_minutes": 120,
            "ingredients": [{"name": "water", "amount": 1, "unit": "l"}],
            "steps": ["Brown the beef.", "Simmer."], "tags": ["soup"],
            "nutrition": {"calories": 1}
        })),
    );
    let addr = serve(vec![page(partial)]).await;
    let id = start(&app, &member, &format!("http://{addr}/stew")).await;
    let job = finished(&app, &member, id).await;
    assert_eq!(job["status"], "done", "{job}");
    let recipe = &job["draft"]["recipe"];
    assert_eq!(recipe["title"], "Stew");
    assert_eq!(recipe["prep_minutes"], 15);
    assert_eq!(recipe["cook_minutes"], 120);
    assert_eq!(
        recipe["ingredient_groups"][0]["ingredients"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        recipe["ingredient_groups"][0]["ingredients"][0]["name"],
        "beef"
    );
    assert_eq!(
        recipe["step_groups"][0]["steps"],
        json!(["Brown the beef.", "Simmer."])
    );
    assert_eq!(recipe["tags"], json!(["main", "soup"]));
    // Nutrition from the page is the page's, not an estimate.
    assert_eq!(recipe["nutrition"]["calories"], 400.0);
    assert!(recipe["nutrition"].get("estimated").is_none());
    http.assert_sent_count(1);
}

#[laravel::test]
async fn an_ai_that_fails_or_finds_no_recipe_gives_a_clear_failure(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let addr = serve(vec![page(PLAIN), page(PLAIN), page(PLAIN)]).await;
    let cases = [
        (chat_reply(json!({"no_recipe": true})), "no_recipe"),
        (json!({"choices": []}), "ai_failed"),
        (json!("not even json"), "ai_failed"),
    ];
    for (answer, failure) in cases {
        let http = client::fake().with("openrouter.ai/*", answer);
        let id = start(&app, &member, &format!("http://{addr}/x")).await;
        let job = finished(&app, &member, id).await;
        assert_eq!(job["failure"], failure, "{job}");
        http.assert_sent_count(1);
    }
}

#[laravel::test]
async fn links_to_private_addresses_are_refused_also_through_a_redirect(app: Application) {
    let (_, member) = admin_and_member(&app).await;
    let http = client::fake();
    for url in [
        "http://10.0.0.5/admin",
        "http://192.168.1.1/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[fd00::1]/",
        "http://[::ffff:10.0.0.1]/",
        "http://localhost.localdomain/",
    ] {
        let id = start(&app, &member, url).await;
        let job = finished(&app, &member, id).await;
        let failure = job["failure"].as_str();
        assert!(
            matches!(failure, Some("address_not_allowed" | "fetch_failed")),
            "{url}: {job}"
        );
        if url != "http://localhost.localdomain/" {
            assert_eq!(failure, Some("address_not_allowed"), "{url}");
        }
    }
    for target in [
        "http://10.0.0.5/secret",
        "http://169.254.169.254/",
        "http://[fd00::1]/",
    ] {
        let addr = serve(vec![redirect(target)]).await;
        let id = start(&app, &member, &format!("http://{addr}/")).await;
        let job = finished(&app, &member, id).await;
        assert_eq!(job["failure"], "address_not_allowed", "{target}: {job}");
        assert!(job.get("draft").is_none());
    }
    http.assert_nothing_sent();
}

#[laravel::test]
async fn an_ai_error_status_is_a_failure_too(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake().with("openrouter.ai/*", 500);
    let addr = serve(vec![page(PLAIN)]).await;
    let id = start(&app, &member, &format!("http://{addr}/x")).await;
    assert_eq!(finished(&app, &member, id).await["failure"], "ai_failed");
    http.assert_sent_count(1);
}

#[laravel::test]
async fn a_bad_link_and_too_many_jobs_are_refused_when_asking(app: Application) {
    let (_, member) = admin_and_member(&app).await;
    for url in [
        "",
        "not a link",
        "ftp://example.com/x",
        "file:///etc/passwd",
        "https://user:pw@example.com/",
    ] {
        app.post("/api/imports")
            .token(&member)
            .json(json!({"kind": "recipe_url", "url": url}))
            .await
            .assert_status(400);
    }
    app.post("/api/imports")
        .token(&member)
        .json(json!({"kind": "nonsense", "url": "https://example.com/"}))
        .await
        .assert_status(400);
    for _ in 0..5 {
        start(&app, &member, "https://example.com/r").await;
    }
    app.post("/api/imports")
        .token(&member)
        .json(json!({"kind": "recipe_url", "url": "https://example.com/r"}))
        .await
        .assert_status(429);
    app.post("/api/imports")
        .json(json!({"kind": "recipe_url", "url": "https://example.com/r"}))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn a_job_is_only_its_creators(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    let id = start(&app, &member, "https://example.com/r").await;
    for token in [&admin] {
        app.get(format!("/api/imports/{id}"))
            .token(token)
            .await
            .assert_status(404);
    }
    app.get(format!("/api/imports/{id}"))
        .await
        .assert_status(401);
    app.get("/api/imports/999")
        .token(&member)
        .await
        .assert_status(404);
    app.get(format!("/api/imports/{id}"))
        .token(&member)
        .await
        .assert_ok();
}

#[laravel::test]
async fn a_job_survives_a_restart_and_a_stuck_job_runs_again(app: Application) {
    use laravel::db::sqlx::Postgres;
    let (_, member) = admin_and_member(&app).await;
    let addr = serve(vec![page(COMPLETE)]).await;
    let id = start(&app, &member, &format!("http://{addr}/pancakes")).await;

    // The server took the job and stopped while it ran: it is running, and
    // quiet, so the next worker takes it again.
    let store = app::repositories::Repository;
    let taken = store.claim_import().await.unwrap().unwrap();
    assert_eq!(taken.id, id);
    assert!(
        store.claim_import().await.unwrap().is_none(),
        "a live job is not taken twice"
    );
    let job = app.get(format!("/api/imports/{id}")).token(&member).await;
    assert_eq!(job.json()["status"], "running");
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query("UPDATE import_jobs SET updated_at = now() - interval '10 minutes'")
        .statement()
        .await
        .unwrap();
    assert_eq!(finished(&app, &member, id).await["status"], "done");
}

#[laravel::test]
async fn a_job_that_keeps_stopping_the_server_is_given_up(app: Application) {
    use laravel::db::sqlx::Postgres;
    let (_, member) = admin_and_member(&app).await;
    let id = start(&app, &member, "https://example.com/r").await;
    let store = app::repositories::Repository;
    for _ in 0..3 {
        assert!(store.claim_import().await.unwrap().is_some());
        laravel::db::default_connection_for::<Postgres>()
            .unwrap()
            .query("UPDATE import_jobs SET updated_at = now() - interval '10 minutes'")
            .statement()
            .await
            .unwrap();
    }
    assert!(store.claim_import().await.unwrap().is_none());
    let job = app
        .get(format!("/api/imports/{id}"))
        .token(&member)
        .await
        .json();
    assert_eq!(
        (job["status"].as_str(), job["failure"].as_str()),
        (Some("failed"), Some("interrupted"))
    );
}

#[laravel::test]
async fn only_the_admin_sees_and_changes_the_ai_settings(app: Application) {
    let (admin, member) = admin_and_member(&app).await;

    // Anyone else, signed in or not, gets the answer for a path that is not there.
    for token in [Some(member.as_str()), None] {
        for method in ["GET", "PUT"] {
            let path = if method == "GET" {
                "/api/admin/ai"
            } else {
                "/api/admin/ai/parsing"
            };
            let mut request = if method == "GET" {
                app.get(path)
            } else {
                app.put(path)
            };
            if let Some(token) = token {
                request = request.token(token);
            }
            let answer = request.json(json!({"provider": "openrouter"})).await;
            assert_eq!(answer.status().as_u16(), 404, "{method}");
        }
    }

    // The default is no AI at all.
    let start = app.get("/api/admin/ai").token(&admin).await;
    start.assert_ok();
    let start = start.json();
    assert_eq!(start["key_configured"], true);
    let jobs = start["jobs"].as_array().unwrap();
    assert_eq!(jobs.len(), 3);
    for job in jobs {
        assert_eq!(job["settings"]["provider"], "none");
        assert_eq!(job["key"], "not_set");
        assert_eq!(job["ready"], false);
    }
    let presets = start["presets"].as_array().unwrap();
    assert!(presets.iter().any(|p| p["provider"] == "openrouter"
        && p["base_url"] == "https://openrouter.ai/api/v1"
        && p["needs_key"] == true));

    // OpenRouter fills in defaults but everything stays editable.
    let saved = app
        .put("/api/admin/ai/parsing")
        .token(&admin)
        .json(json!({"provider": "openrouter", "model": "anthropic/claude-haiku"}))
        .await;
    saved.assert_ok();
    assert_eq!(
        saved.json()["settings"],
        json!({"provider": "openrouter", "model": "anthropic/claude-haiku"})
    );
    assert_eq!(saved.json()["ready"], false, "no key yet");
    app.put("/api/admin/secrets/ai_key_parsing")
        .token(&admin)
        .json(json!({"action": "replace", "value": KEY}))
        .await
        .assert_ok();
    let shown = app.get("/api/admin/ai").token(&admin).await;
    assert!(!shown.text().contains(KEY));
    assert_eq!(shown.json()["jobs"][0]["ready"], true);
    assert_eq!(shown.json()["jobs"][0]["key"], "set");

    // A self-hosted, compatible provider: any address, no key needed.
    let custom = app
        .put("/api/admin/ai/vision")
        .token(&admin)
        .json(json!({"provider": "custom", "base_url": "http://litellm.lan:4000/v1/", "model": "llava"}))
        .await;
    custom.assert_ok();
    assert_eq!(
        custom.json()["settings"]["base_url"],
        "http://litellm.lan:4000/v1"
    );
    assert_eq!(custom.json()["ready"], true);

    // Bad values are refused, an unknown job does not exist, and none turns it off.
    for body in [
        json!({"provider": "custom", "base_url": "ftp://x/v1", "model": "m"}),
        json!({"provider": "custom", "base_url": "https://user:pw@x/v1", "model": "m"}),
        json!({"provider": "custom", "base_url": "https://x/v1", "model": "m".repeat(300)}),
        json!({"provider": "skynet"}),
    ] {
        app.put("/api/admin/ai/parsing")
            .token(&admin)
            .json(body)
            .await
            .assert_status(400);
    }
    app.put("/api/admin/ai/nonsense")
        .token(&admin)
        .json(json!({"provider": "none"}))
        .await
        .assert_status(404);
    let off = app
        .put("/api/admin/ai/parsing")
        .token(&admin)
        .json(json!({"provider": "none", "base_url": "http://ignored"}))
        .await;
    assert_eq!(off.json()["settings"], json!({"provider": "none"}));
    assert_eq!(off.json()["ready"], false);
}

#[laravel::test]
async fn the_ai_key_never_reaches_an_answer_a_job_or_a_log(app: Application) {
    let logs = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    #[derive(Clone)]
    struct Sink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
    impl std::io::Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Sink {
        type Writer = Self;
        fn make_writer(&'a self) -> Self {
            self.clone()
        }
    }
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(Sink(logs.clone()))
            .finish(),
    );
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let _http = client::fake().with("openrouter.ai/*", 401);
    let addr = serve(vec![page(PLAIN)]).await;
    let id = start(&app, &member, &format!("http://{addr}/x")).await;
    let job = finished(&app, &member, id).await;
    assert_eq!(job["failure"], "ai_failed");
    for text in [
        job.to_string(),
        app.get("/api/admin/ai")
            .token(&admin)
            .await
            .text()
            .to_string(),
        app.get("/api/admin/secrets")
            .token(&admin)
            .await
            .text()
            .to_string(),
    ] {
        assert!(!text.contains(KEY));
    }
    let written = String::from_utf8_lossy(&logs.lock().unwrap()).into_owned();
    assert!(!written.is_empty(), "the log was not captured");
    assert!(!written.contains(KEY), "the AI key reached the log");
}

#[laravel::test]
async fn pages_are_loaded_safely(_app: Application) {
    use app::import::fetch::{MAX_PAGE_BYTES, Reach, fetch_page};
    use app::protocol::import::ImportFailure;
    let open = Reach {
        allow_loopback: true,
    };

    let addr = serve(vec![redirect("/final"), page("<p>hello</p>")]).await;
    let loaded = fetch_page(&format!("http://{addr}/start"), open)
        .await
        .unwrap();
    assert_eq!(loaded.html, "<p>hello</p>");
    assert!(loaded.url.ends_with("/final"));

    let hop = redirect("/again");
    let addr = serve(vec![hop; 8]).await;
    assert_eq!(
        fetch_page(&format!("http://{addr}/"), open)
            .await
            .unwrap_err(),
        ImportFailure::FetchFailed
    );

    let addr = serve(vec![page(&"x".repeat(MAX_PAGE_BYTES + 1))]).await;
    assert_eq!(
        fetch_page(&format!("http://{addr}/"), open)
            .await
            .unwrap_err(),
        ImportFailure::TooLarge
    );
    let addr = serve(vec![
        "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\nContent-Length: 2\r\nConnection: close\r\n\r\n%P".into(),
    ])
    .await;
    assert_eq!(
        fetch_page(&format!("http://{addr}/"), open)
            .await
            .unwrap_err(),
        ImportFailure::NotAPage
    );
    let addr = serve(vec![
        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
    ])
    .await;
    assert_eq!(
        fetch_page(&format!("http://{addr}/"), open)
            .await
            .unwrap_err(),
        ImportFailure::FetchFailed
    );
    for status in [401, 403, 429] {
        let addr = serve(vec![format!(
            "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )])
        .await;
        assert_eq!(
            fetch_page(&format!("http://{addr}/"), open)
                .await
                .unwrap_err(),
            ImportFailure::Blocked,
            "{status}"
        );
    }
    // Without the test switch even this machine is off limits.
    let addr = serve(vec![page("<p>x</p>")]).await;
    assert_eq!(
        fetch_page(&format!("http://{addr}/"), Reach::default())
            .await
            .unwrap_err(),
        ImportFailure::AddressNotAllowed
    );
}

// --- Pasted text and photos (#27) ---

/// What a JPEG starts with; the server decides the type by the bytes.
fn jpeg(extra: usize) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10, b'J', b'F', b'I', b'F'];
    bytes.resize(bytes.len() + extra, 7);
    bytes
}

async fn set_up_vision(app: &Application, admin: &str) {
    app.put("/api/admin/ai/vision")
        .token(admin)
        .json(json!({"provider": "openrouter", "model": "vision-model"}))
        .await
        .assert_ok();
    app.put("/api/admin/secrets/ai_key_vision")
        .token(admin)
        .json(json!({"action": "replace", "value": KEY}))
        .await
        .assert_ok();
}

async fn start_photo(
    app: &Application,
    token: &str,
    bytes: Vec<u8>,
) -> laravel::testing::TestResponse {
    app.post("/api/imports/photo?language=de")
        .token(token)
        .body(bytes)
        .await
}

async fn start_text(app: &Application, token: &str, text: &str) -> laravel::testing::TestResponse {
    app.post("/api/imports")
        .token(token)
        .json(json!({"kind": "recipe_text", "text": text, "language": "de"}))
        .await
}

#[laravel::test]
async fn pasted_text_becomes_a_draft_without_guessing_amounts_or_sections(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "title": "Pizza",
            "description": "From my cookbook, as in the text",
            "servings": 2,
            "ingredients": [
                {"name": "Mehl", "amount": 500, "unit": "g", "group": "Teig"},
                {"name": "Hefe", "amount": null, "unit": null, "group": "Teig"},
                {"name": "Tomaten", "amount": null, "group": "Belag"}
            ],
            "steps": [
                {"group": "Teig", "text": "Kneten."},
                {"group": "Belag", "text": "Belegen."}
            ]
        })),
    );
    let reply = start_text(&app, &member, "Pizza: 500 g Mehl, Hefe, Tomaten ...").await;
    reply.assert_ok();
    assert_eq!(reply.json()["kind"], "recipe_text");
    let job = finished(&app, &member, reply.json()["id"].as_u64().unwrap()).await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["draft"]["ai_used"], true);
    let recipe = &job["draft"]["recipe"];
    // No link to make up, and a description about the source is dropped.
    assert!(recipe.get("source").is_none());
    assert!(recipe.get("description").is_none());
    let groups = recipe["ingredient_groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0]["name"], "Teig");
    // An amount that the text does not give is empty.
    assert!(groups[0]["ingredients"][1].get("amount").is_none());
    assert!(groups[1]["ingredients"][0].get("amount").is_none());
    assert_eq!(recipe["step_groups"][1]["name"], "Belag");
    http.assert_sent(|request| {
        request.data()["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("500 g Mehl")
            && request.data()["model"] == "openai/gpt-4o-mini"
    });
}

#[laravel::test]
async fn text_over_the_limit_or_empty_is_refused_before_a_job_starts(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake();
    let limit = "ä".repeat(20_000);
    start_text(&app, &member, &limit).await.assert_ok();
    let reply = start_text(&app, &member, &format!("{limit}x")).await;
    reply.assert_status(400);
    assert_eq!(reply.json()["code"], "import_text_too_long");
    start_text(&app, &member, "   ").await.assert_status(400);
    // Only the one job at the limit exists.
    app.get("/api/imports/2")
        .token(&member)
        .await
        .assert_status(404);
    http.assert_nothing_sent();
}

#[laravel::test]
async fn text_without_an_ai_says_so(app: Application) {
    let (_, member) = admin_and_member(&app).await;
    let http = client::fake();
    let reply = start_text(&app, &member, "Soup: water").await;
    let job = finished(&app, &member, reply.json()["id"].as_u64().unwrap()).await;
    assert_eq!(job["failure"], "ai_not_set_up");
    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_photo_is_read_by_the_vision_ai_and_not_kept(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "title": "Kuchen", "ingredients": [{"name": "Zucker", "amount": 100, "unit": "g"}],
            "steps": ["Backen."]
        })),
    );
    let reply = start_photo(&app, &member, jpeg(100)).await;
    reply.assert_ok();
    assert_eq!(reply.json()["kind"], "recipe_photo");
    let job = finished(&app, &member, reply.json()["id"].as_u64().unwrap()).await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["draft"]["recipe"]["title"], "Kuchen");
    assert_eq!(job["draft"]["ai_used"], true);
    http.assert_sent(|request| {
        let content = &request.data()["messages"][1]["content"];
        request.data()["model"] == "vision-model"
            && content[1]["image_url"]["url"]
                .as_str()
                .is_some_and(|url| url.starts_with("data:image/jpeg;base64,/9j/"))
            && request.has_header("authorization", &format!("Bearer {KEY}"))
    });
    // The picture does not stay in the database once the job ended.
    use laravel::db::sqlx::Postgres;
    let kept = laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query("UPDATE import_jobs SET step = step WHERE payload IS NOT NULL")
        .statement()
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(kept, 0);
}

#[laravel::test]
async fn photos_over_the_limit_or_of_another_type_are_refused_before_a_job(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    let http = client::fake();
    let too_big = start_photo(&app, &member, jpeg(10 * 1024 * 1024)).await;
    too_big.assert_status(413);
    assert_eq!(too_big.json()["code"], "file_too_large");
    let pdf = start_photo(&app, &member, b"%PDF-1.7 hello".to_vec()).await;
    pdf.assert_status(415);
    start_photo(&app, &member, Vec::new())
        .await
        .assert_status(415);
    // The types the ticket names are all taken.
    for bytes in [
        b"\x89PNG\r\n\x1a\nxxxx".to_vec(),
        b"RIFF\0\0\0\0WEBPxxxx".to_vec(),
        b"GIF89axxxx".to_vec(),
    ] {
        start_photo(&app, &member, bytes).await.assert_ok();
    }
    app.get("/api/imports/5")
        .token(&member)
        .await
        .assert_status(404);
    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_model_that_cannot_read_images_gives_a_clear_failure(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    // Refused by the provider, as most do for a model without image input.
    let _http = client::fake().with("openrouter.ai/*", 400);
    let id = start_photo(&app, &member, jpeg(10)).await.json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "images_not_supported"
    );
    // Or by the model itself.
    let _http = client::fake().with("openrouter.ai/*", chat_reply(json!({"no_image": true})));
    let id = start_photo(&app, &member, jpeg(10)).await.json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "images_not_supported"
    );
    // A photo without a recipe is a different failure.
    let _http = client::fake().with("openrouter.ai/*", chat_reply(json!({"no_recipe": true})));
    let id = start_photo(&app, &member, jpeg(10)).await.json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "nothing_readable"
    );
}

#[laravel::test]
async fn a_photo_needs_the_vision_ai_not_the_parsing_one(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake();
    let id = start_photo(&app, &member, jpeg(10)).await.json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "ai_not_set_up"
    );
    http.assert_nothing_sent();
}

// --- Short videos (#28) ---

async fn set_up_all_ai(app: &Application, admin: &str) {
    set_up_ai(app, admin).await;
    set_up_vision(app, admin).await;
    app.put("/api/admin/ai/transcription")
        .token(admin)
        .json(json!({"provider": "openrouter"}))
        .await
        .assert_ok();
    app.put("/api/admin/secrets/ai_key_transcription")
        .token(admin)
        .json(json!({"action": "replace", "value": KEY}))
        .await
        .assert_ok();
}

async fn start_video(app: &Application, token: &str, url: &str) -> laravel::testing::TestResponse {
    app.post("/api/imports")
        .token(token)
        .json(json!({"kind": "recipe_video", "url": url, "language": "de"}))
        .await
}

/// The video tests look at one shared work folder, so they run one at a time.
static ONE_VIDEO_TEST: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Whether the folder the video jobs work in holds nothing.
fn no_temporary_files() -> bool {
    std::fs::read_dir(app::testing::video_work_dir())
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(true)
}

#[cfg(unix)]
#[laravel::test]
async fn a_public_video_becomes_a_recipe_with_its_link_and_leaves_no_files(app: Application) {
    let _one = ONE_VIDEO_TEST.lock().await;
    let (admin, member) = admin_and_member(&app).await;
    set_up_all_ai(&app, &admin).await;
    let http = client::fake()
        .with(
            "openrouter.ai/api/v1/audio/transcriptions",
            json!({"text": "Dann 250 ml Wasser dazu."}),
        )
        .with(
            "openrouter.ai/api/v1/chat/completions",
            chat_reply(json!({
                "title": "Pizza", "ingredients": [
                    {"name": "Mehl", "amount": 500, "unit": "g"},
                    {"name": "Wasser", "amount": 250, "unit": "ml"}],
                "steps": ["Kneten."]
            })),
        );
    let link = "https://www.instagram.com/reel/abc/";
    let reply = start_video(&app, &member, link).await;
    reply.assert_ok();
    assert_eq!(reply.json()["kind"], "recipe_video");
    let job = finished(&app, &member, reply.json()["id"].as_u64().unwrap()).await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["draft"]["ai_used"], true);
    assert_eq!(job["draft"]["recipe"]["title"], "Pizza");
    assert_eq!(job["draft"]["recipe"]["source"], link);
    assert!(no_temporary_files());

    // The sound went to the transcription model as MP3, and the chat model
    // got the caption, the spoken words and four frames.
    http.assert_sent(|request| {
        request.url() == "https://openrouter.ai/api/v1/audio/transcriptions"
            && request.data()["input_audio"]["format"] == "mp3"
            && request.data()["model"] == "openai/whisper-1"
            && request.data()["language"] == "de"
            && request.has_header("authorization", &format!("Bearer {KEY}"))
    });
    http.assert_sent(|request| {
        let content = &request.data()["messages"][1]["content"];
        let text = content[0]["text"].as_str().unwrap_or("");
        request.url().ends_with("/chat/completions")
            && request.data()["model"] == "vision-model"
            && text.contains("500 g flour")
            && text.contains("250 ml Wasser")
            && content.as_array().unwrap().len() == 5
            && content[1]["image_url"]["url"]
                .as_str()
                .is_some_and(|u| u.starts_with("data:image/jpeg;base64,"))
    });
}

#[cfg(unix)]
#[laravel::test]
async fn a_video_without_sound_or_transcription_uses_the_caption(app: Application) {
    let _one = ONE_VIDEO_TEST.lock().await;
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake().with(
        "openrouter.ai/api/v1/chat/completions",
        chat_reply(json!({"title": "Pizza", "ingredients": [{"name": "Mehl", "amount": 500, "unit": "g"}]})),
    );
    // Only the text AI: no frames, no sound.
    let id = start_video(&app, &member, "https://www.tiktok.com/@u/video/1")
        .await
        .json()["id"]
        .as_u64()
        .unwrap();
    let job = finished(&app, &member, id).await;
    assert_eq!(job["status"], "done", "{job}");
    http.assert_sent(|request| {
        request.data()["model"] == "openai/gpt-4o-mini"
            && request.data()["messages"][1]["content"]
                .as_array()
                .is_some_and(|parts| parts.len() == 1)
    });
    http.assert_sent_count(1);
    assert!(no_temporary_files());
}

#[cfg(unix)]
#[laravel::test]
async fn private_long_and_unsupported_videos_give_clear_messages(app: Application) {
    let _one = ONE_VIDEO_TEST.lock().await;
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake();
    // Not a supported platform: refused when asking, no job.
    let reply = start_video(&app, &member, "https://example.com/video.mp4").await;
    reply.assert_status(400);
    assert_eq!(reply.json()["code"], "unsupported_video");
    start_video(&app, &member, "https://evilyoutube.com/x")
        .await
        .assert_status(400);
    start_video(&app, &member, "not a link")
        .await
        .assert_status(400);
    app.get("/api/imports/1")
        .token(&member)
        .await
        .assert_status(404);

    for (link, failure) in [
        (
            "https://www.instagram.com/reel/private/",
            "video_unavailable",
        ),
        ("https://www.youtube.com/watch/long", "video_too_long"),
    ] {
        let id = start_video(&app, &member, link).await.json()["id"]
            .as_u64()
            .unwrap();
        let job = finished(&app, &member, id).await;
        assert_eq!(job["failure"], failure, "{job}");
        assert!(no_temporary_files(), "{link}");
    }
    http.assert_nothing_sent();
}

#[cfg(unix)]
#[laravel::test]
async fn a_video_needs_an_ai_and_a_readable_source(app: Application) {
    let _one = ONE_VIDEO_TEST.lock().await;
    let (admin, member) = admin_and_member(&app).await;
    let http = client::fake();
    let id = start_video(&app, &member, "https://youtu.be/abc")
        .await
        .json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "ai_not_set_up"
    );
    assert!(no_temporary_files());

    // A video whose frames and words hold no recipe.
    set_up_ai(&app, &admin).await;
    set_up_vision(&app, &admin).await;
    let _ = http;
    let _http = client::fake().with(
        "openrouter.ai/api/v1/chat/completions",
        chat_reply(json!({"no_recipe": true})),
    );
    let id = start_video(&app, &member, "https://youtu.be/abc")
        .await
        .json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        finished(&app, &member, id).await["failure"],
        "nothing_readable"
    );
    assert!(no_temporary_files());
}

// --- Adding the missing part of a recipe with AI (#29) ---

fn pizza() -> serde_json::Value {
    json!({
        "title": "Pizza", "servings": 4,
        "ingredient_groups": [
            {"ingredients": [{"name": "Tomatoes", "amount": 2.0}, {"name": "Dough"}]}
        ],
        "step_groups": [{"steps": ["Top the dough.", "Bake."]}],
        "tags": []
    })
}

async fn complete(app: &Application, token: &str, message: &str) -> laravel::testing::TestResponse {
    app.post("/api/recipes/complete")
        .token(token)
        .json(json!({"recipe": pizza(), "message": message, "language": "en"}))
        .await
}

#[laravel::test]
async fn the_ai_writes_only_the_missing_part_and_nothing_is_saved(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "ingredients": [
                {"name": "dough", "amount": 1},
                {"group": "Dough", "name": "Flour", "amount": 500, "unit": "g"},
                {"group": "Dough", "name": "Water", "amount": 300, "unit": "ml"}
            ],
            "steps": [
                {"group": "Dough", "text": "Knead flour and water."},
                {"text": "bake."}
            ]
        })),
    );
    let reply = complete(&app, &member, "how to make the dough").await;
    reply.assert_ok();
    let added = reply.json();
    // The duplicates of "Dough" and "Bake." are gone, the section is new.
    let groups = added["ingredient_groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1, "{added}");
    assert_eq!(groups[0]["name"], "Dough");
    assert_eq!(groups[0]["ingredients"][0]["name"], "Flour");
    assert_eq!(added["step_groups"].as_array().unwrap().len(), 1);
    assert_eq!(
        added["step_groups"][0]["steps"],
        json!(["Knead flour and water."])
    );
    // The AI was told the recipe and the message, with the key in a header only.
    http.assert_sent(|request| {
        let data = request.data();
        let user = data["messages"][1]["content"].as_str().unwrap();
        user.contains("Top the dough.")
            && user.contains("how to make the dough")
            && request.has_header("authorization", &format!("Bearer {KEY}"))
            && !String::from_utf8_lossy(request.body()).contains(KEY)
    });
    // Asking saved nothing.
    let recipes = app.get("/api/recipes?since=0").token(&member).await;
    recipes.assert_ok();
    assert_eq!(recipes.json()["recipes"].as_array().unwrap().len(), 0);
}

#[laravel::test]
async fn completing_a_recipe_checks_the_message_and_the_ai(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    let http = client::fake();
    // Without an AI there is a clear answer, and nothing is sent anywhere.
    let none = complete(&app, &member, "the dough").await;
    none.assert_status(409);
    assert_eq!(none.json()["code"], "ai_not_set_up");
    set_up_ai(&app, &admin).await;
    complete(&app, &member, "   ").await.assert_status(400);
    let long = complete(&app, &member, &"x".repeat(1001)).await;
    long.assert_status(400);
    assert_eq!(long.json()["code"], "message_too_long");
    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_failing_ai_or_a_stranger_cannot_complete_a_recipe(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_ai(&app, &admin).await;
    let _http = client::fake().with("openrouter.ai/*", 500);
    let failed = complete(&app, &member, "the dough").await;
    failed.assert_status(502);
    assert_eq!(failed.json()["code"], "ai_failed");
    let _http = client::fake().with("openrouter.ai/*", json!({"choices": []}));
    complete(&app, &member, "the dough")
        .await
        .assert_status(502);
    // An answer with nothing to add is an empty addition, not an error.
    let _http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({"ingredients": [], "steps": []})),
    );
    let empty = complete(&app, &member, "the dough").await;
    empty.assert_ok();
    assert_eq!(empty.json()["ingredient_groups"], json!([]));
    app.post("/api/recipes/complete")
        .json(json!({"recipe": pizza(), "message": "x"}))
        .await
        .assert_status(401);
}

// --- Reading receipt photos with AI (#35) ---

async fn upload_photo(app: &Application, token: &str, bytes: Vec<u8>, kind: &str) -> u64 {
    let reply = app
        .post("/api/documents?name=receipt")
        .token(token)
        .header("content-type", kind)
        .body(bytes)
        .await;
    reply.assert_ok();
    reply.json()["id"].as_u64().unwrap()
}

async fn start_receipt_read(
    app: &Application,
    token: &str,
    photo: u64,
    key: &str,
) -> laravel::testing::TestResponse {
    app.post("/api/receipts/read")
        .token(token)
        .json(json!({"key": key, "space": {"kind": "personal"}, "photo": photo, "language": "de"}))
        .await
}

async fn receipts(app: &Application, token: &str) -> Vec<serde_json::Value> {
    app.tick("run-imports").await.unwrap();
    let reply = app.get("/api/receipts?since=0").token(token).await;
    reply.assert_ok();
    reply.json()["receipts"].as_array().unwrap().clone()
}

async fn category(app: &Application, token: &str, name: &str) -> u64 {
    let reply = app
        .post("/api/expense-categories")
        .token(token)
        .json(json!({"key": uuid_like(name), "space": {"kind": "personal"}, "name": name}))
        .await;
    reply.assert_ok();
    reply.json()["id"].as_u64().unwrap()
}

/// A fixed key per name, so that a test does not need a random one.
fn uuid_like(name: &str) -> String {
    let hex: String =
        name.bytes().map(|b| format!("{b:02x}")).collect::<String>() + &"0".repeat(32);
    format!(
        "{}-{}-4{}-8{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[13..16],
        &hex[17..20],
        &hex[20..32]
    )
}

const RECEIPT_KEY: &str = "11111111-1111-4111-8111-111111111111";

#[laravel::test]
async fn a_receipt_photo_pre_fills_a_receipt_that_a_person_checks(app: Application) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    let groceries = category(&app, &member, "Groceries").await;
    let other = category(&app, &admin, "Admins only").await;
    let http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({
            "shop": "Corner Shop", "date": "2026-02-30", "total": 5.58,
            "items": [
                {"name": "Milk", "amount": 1.29, "category": groceries},
                {"name": "Soap", "amount": 4.29, "category": other},
                {"name": "Unclear", "amount": null}
            ]
        })),
    );
    let photo = upload_photo(&app, &member, jpeg(50), "image/jpeg").await;
    let started = start_receipt_read(&app, &member, photo, RECEIPT_KEY).await;
    started.assert_ok();
    // The receipt exists at once, empty and being read.
    assert_eq!(started.json()["read"], "reading");
    assert_eq!(started.json()["photo"], photo);
    let id = started.json()["id"].as_u64().unwrap();

    let all = receipts(&app, &member).await;
    assert_eq!(all.len(), 1);
    let r = &all[0];
    assert_eq!(
        (r["id"].as_u64(), r["read"].as_str()),
        (Some(id), Some("check"))
    );
    assert_eq!(r["shop"], "Corner Shop");
    assert_eq!(r["total"], 558);
    // An impossible date is not kept; a category of another space is dropped.
    assert_eq!(r["day"], "");
    assert_eq!(r["items"].as_array().unwrap().len(), 2);
    assert_eq!(r["items"][0]["category"], groceries);
    assert!(r["items"][1].get("category").is_none());
    assert_eq!(r["converted"], false);
    assert_eq!(r["photo"], photo);
    // Nothing became an expense.
    let expenses = app.get("/api/expenses?since=0").token(&member).await;
    assert_eq!(expenses.json()["expenses"].as_array().unwrap().len(), 0);
    // The AI got the image and only the member's categories, with the key in a header.
    http.assert_sent(|request| {
        let data = request.data();
        let system = data["messages"][0]["content"].as_str().unwrap();
        system.contains(&format!("{groceries} = Groceries"))
            && !system.contains("Admins only")
            && data["model"] == "vision-model"
            && data["messages"][1]["content"][1]["image_url"]["url"]
                .as_str()
                .is_some_and(|u| u.starts_with("data:image/jpeg;base64,"))
            && request.has_header("authorization", &format!("Bearer {KEY}"))
    });

    // It cannot be converted before it is checked.
    let unchecked = app
        .put(format!("/api/receipts/{id}"))
        .token(&member)
        .json(
            json!({"shop": "Corner Shop", "day": "2026-12-05", "total": 558, "converted": true,
                     "items": [{"name": "Milk", "amount": 129}, {"name": "Soap", "amount": 429}]}),
        )
        .await;
    unchecked.assert_status(400);
    // Saving it, whatever the client says about its state, is checking it.
    let saved = app
        .put(format!("/api/receipts/{id}"))
        .token(&member)
        .json(
            json!({"shop": "Corner Shop", "day": "2026-12-05", "total": 558, "read": "check",
                     "items": [{"name": "Milk", "amount": 129}, {"name": "Soap", "amount": 429}]}),
        )
        .await;
    saved.assert_ok();
    assert!(saved.json().get("read").is_none());
    assert!(receipts(&app, &member).await[0].get("read").is_none());
}

#[laravel::test]
async fn without_an_ai_or_when_it_fails_the_receipt_is_failed_and_can_be_typed_in(
    app: Application,
) {
    let (admin, member) = admin_and_member(&app).await;
    let http = client::fake();
    let photo = upload_photo(&app, &member, jpeg(50), "image/jpeg").await;
    // No AI set up.
    start_receipt_read(&app, &member, photo, RECEIPT_KEY)
        .await
        .assert_ok();
    assert_eq!(receipts(&app, &member).await[0]["read"], "failed");
    http.assert_nothing_sent();

    // An AI that fails, a model that cannot read images, and something that is not a receipt.
    set_up_vision(&app, &admin).await;
    for (n, answer) in [
        (2, client::fake().with("openrouter.ai/*", 500)),
        (
            3,
            client::fake().with("openrouter.ai/*", chat_reply(json!({"no_image": true}))),
        ),
        (
            4,
            client::fake().with("openrouter.ai/*", chat_reply(json!({"no_receipt": true}))),
        ),
    ] {
        let _http = answer;
        let key = format!("11111111-1111-4111-8111-11111111111{n}");
        start_receipt_read(&app, &member, photo, &key)
            .await
            .assert_ok();
        let all = receipts(&app, &member).await;
        assert_eq!(all.len(), n, "{all:?}");
        assert!(all.iter().all(|r| r["read"] == "failed"), "{all:?}");
    }

    // A failed receipt is typed in the ordinary way, which makes it an ordinary receipt.
    let all = receipts(&app, &member).await;
    let id = all[0]["id"].as_u64().unwrap();
    let typed = app
        .put(format!("/api/receipts/{id}"))
        .token(&member)
        .json(json!({"shop": "Shop", "day": "2026-12-05", "total": 1000, "photo": photo, "items": []}))
        .await;
    typed.assert_ok();
    assert!(typed.json().get("read").is_none());
}

#[laravel::test]
async fn a_photo_that_is_not_a_picture_is_a_failed_receipt_and_a_retry_reads_it_once(
    app: Application,
) {
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    let http = client::fake();
    let pdf = upload_photo(&app, &member, b"%PDF-1.4 x".to_vec(), "application/pdf").await;
    start_receipt_read(&app, &member, pdf, RECEIPT_KEY)
        .await
        .assert_ok();
    assert_eq!(receipts(&app, &member).await[0]["read"], "failed");
    http.assert_nothing_sent();

    // The same key again is the same receipt, and no second job.
    let _http = client::fake().with(
        "openrouter.ai/*",
        chat_reply(json!({"shop": "Shop", "total": 1})),
    );
    let photo = upload_photo(&app, &member, jpeg(20), "image/jpeg").await;
    let key = "22222222-2222-4222-8222-222222222222";
    let first = start_receipt_read(&app, &member, photo, key).await.json()["id"].clone();
    let second = start_receipt_read(&app, &member, photo, key).await.json()["id"].clone();
    assert_eq!(first, second);
    let all = receipts(&app, &member).await;
    assert_eq!(all.len(), 2);
    _http.assert_sent_count(1);
}

#[laravel::test]
async fn someone_elses_photo_cannot_be_read_and_a_lost_job_fails_the_receipt(app: Application) {
    use laravel::db::sqlx::Postgres;
    let (admin, member) = admin_and_member(&app).await;
    set_up_vision(&app, &admin).await;
    let _http = client::fake();
    let theirs = upload_photo(&app, &admin, jpeg(20), "image/jpeg").await;
    // A photo the person may not see is reported like one that does not exist.
    let refused = start_receipt_read(&app, &member, theirs, RECEIPT_KEY).await;
    assert!(refused.status().is_client_error(), "{}", refused.text());

    // A job that is gone, such as one given up after the server kept stopping, does not leave a receipt waiting.
    let mine = upload_photo(&app, &member, jpeg(20), "image/jpeg").await;
    start_receipt_read(&app, &member, mine, "33333333-3333-4333-8333-333333333333")
        .await
        .assert_ok();
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query("UPDATE import_jobs SET status = 'failed' WHERE kind = 'receipt_photo'")
        .statement()
        .await
        .unwrap();
    assert_eq!(receipts(&app, &member).await[0]["read"], "failed");
}
