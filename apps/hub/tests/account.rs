//! Signing up, in and out of the Hub's dashboard (#298): the first account is
//! the admin, and sign-up closes after it.

use laravel::testing::prelude::*;

async fn sign_up(app: &Application, email: &str) -> laravel::testing::TestResponse {
    app.post("/register")
        .json(json!({"name": "Ada", "email": email, "password": "correct horse"}))
        .await
}

#[laravel::test]
async fn without_an_account_the_hub_asks_for_its_admin(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login").await.assert_redirect_to("/register");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Register")
        .equals("open", true);
}

#[laravel::test]
async fn the_first_sign_up_is_the_admin_and_closes_sign_up(app: Application) {
    let signed_up = sign_up(&app, " Ada@Example.org ").await;
    signed_up.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&signed_up)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Dashboard")
        .equals("admin", "Ada");
    app.assert_database_has("users", json!({"email": "ada@example.org"}))
        .await;

    let out = app.post("/logout").with_cookies_from(&signed_up).await;
    out.assert_redirect_to("/login");
    app.get("/")
        .with_cookies_from(&out)
        .await
        .assert_redirect_to("/login");

    // A second sign-up is refused, and the page says sign-up is closed.
    app.get("/register")
        .await
        .assert_inertia()
        .component("Hub/Register")
        .equals("open", false);
    sign_up(&app, "bea@example.org")
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("users", 1).await;
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Login");
}

#[laravel::test]
async fn the_admin_signs_in_with_the_password(app: Application) {
    sign_up(&app, "ada@example.org").await;
    app.post("/logout").await;

    app.post("/login")
        .json(json!({"email": "ada@example.org", "password": "wrong horse"}))
        .await
        .assert_redirect();
    app.get("/").await.assert_redirect_to("/login");

    let signed_in = app
        .post("/login")
        .json(json!({"email": "ADA@example.org", "password": "correct horse"}))
        .await;
    signed_in.assert_redirect_to("/");
    app.get("/").with_cookies_from(&signed_in).await.assert_ok();
}

#[laravel::test]
async fn a_weak_sign_up_is_refused(app: Application) {
    app.post("/register")
        .json(json!({"name": "Ada", "email": "ada@example.org", "password": "short"}))
        .await
        .assert_redirect();
    app.post("/register")
        .json(json!({"name": "Ada", "email": "not an address", "password": "correct horse"}))
        .await
        .assert_redirect();
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn the_hub_reports_its_health(app: Application) {
    app.get("/up").await.assert_ok();
}
