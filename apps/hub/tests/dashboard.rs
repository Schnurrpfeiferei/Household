//! The Hub's admin dashboard (#300): the overview, servers, players, events
//! and raids, as the signed-in admin sees them.

use laravel::db::sqlx::{AssertSqlSafe, Postgres};
use laravel::testing::prelude::*;

async fn sql(statement: &str) {
    laravel::db::default_connection_for::<Postgres>()
        .unwrap()
        .query(AssertSqlSafe(statement.to_owned()))
        .statement()
        .await
        .unwrap();
}

/// Signs the admin up, and the cookies that keep them signed in.
async fn admin(app: &Application) -> laravel::testing::TestResponse {
    let reply = app
        .post("/register")
        .json(json!({"name": "Admin", "email": "admin@example.org", "password": "correct horse"}))
        .await;
    reply.assert_redirect_to("/");
    reply
}

/// Two servers: `home.example.org`, verified and still on probation, with
/// Ada (sharing) and Bea, and `new.example.org`, not verified, with Cy.
async fn two_servers() {
    sql(
        "INSERT INTO hub_instances (id, domain, email, name, public_key, challenge,
           verified_at, ranked_from)
         VALUES (1, 'home.example.org', 'a@example.org', 'Home', 'k', 'c',
                 now(), now() + interval '7 days'),
                (2, 'new.example.org', 'b@example.org', 'New', 'k', 'c', NULL, NULL)",
    )
    .await;
    sql(
        "INSERT INTO hub_players (instance_id, local_user, name, friend_code, share_stats)
         VALUES (1, 1, 'Ada', 'ADA00001', true),
                (1, 2, 'Bea', 'BEA00002', false),
                (2, 1, 'Cy', 'CY000003', false)",
    )
    .await;
}

#[laravel::test]
async fn the_pages_need_the_admin(app: Application) {
    for page in ["/", "/servers", "/players", "/events", "/raids"] {
        app.get(page).await.assert_redirect_to("/login");
    }
    app.post("/servers/1/probation")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn the_overview_counts_servers_and_players(app: Application) {
    let signed_in = admin(&app).await;
    two_servers().await;
    sql("UPDATE hub_instances SET banned_at = now(), ban_reason = 'x' WHERE id = 2").await;
    let page = app.get("/?days=30").with_cookies_from(&signed_in).await;
    page.assert_ok()
        .assert_inertia()
        .component("Hub/Dashboard")
        .equals("overview.days", 30)
        .equals("overview.servers", 2)
        .equals("overview.verified", 1)
        .equals("overview.ranked", 0)
        .equals("overview.banned", 1)
        .equals("overview.players", 3)
        .equals("overview.sharing", 1);
    // A range that is not offered falls back to a month.
    app.get("/?days=5")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("overview.days", 30);
}

#[laravel::test]
async fn probation_can_be_ended_early(app: Application) {
    let signed_in = admin(&app).await;
    two_servers().await;
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("overview.ranked", 0);
    app.post("/servers/1/probation")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect();
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("overview.ranked", 1);
    // A server that never passed the domain check is not on probation.
    app.post("/servers/2/probation")
        .with_cookies_from(&signed_in)
        .await
        .assert_status(404);
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("overview.ranked", 1);
}

#[laravel::test]
async fn players_are_listed_and_searched(app: Application) {
    let signed_in = admin(&app).await;
    two_servers().await;
    app.get("/players")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Players")
        .equals("players.total", 3)
        .equals("players.page", 1);
    app.get("/players?search=bea")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("search", "bea")
        .equals("players.total", 1)
        .equals("players.players.0.name", "Bea")
        .equals("players.players.0.server", "home.example.org")
        .equals("players.players.0.shares_stats", false);
    // A server's domain finds its people too.
    app.get("/players?search=new.example")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("players.total", 1)
        .equals("players.players.0.name", "Cy");
}

#[laravel::test]
async fn events_and_raids_are_set_here(app: Application) {
    let signed_in = admin(&app).await;
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let monday = today
        .checked_sub(jiff::Span::new().days(i64::from(today.weekday().to_monday_zero_offset())))
        .unwrap()
        .to_string();
    let event = |weeks: u32| {
        json!({"title": "Cook-off", "metric": "meals_cooked", "goal": 30,
               "starts_on": monday, "weeks": weeks,
               "reward": {"kind": "chest", "key": "wooden"}})
    };
    // Too long an event is refused, and says why.
    let refused = app
        .post("/events")
        .with_cookies_from(&signed_in)
        .json(event(9))
        .await;
    refused.assert_redirect();
    app.assert_database_count("hub_events", 0).await;
    app.post("/events")
        .with_cookies_from(&signed_in)
        .json(event(2))
        .await
        .assert_redirect();
    app.get("/events")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hub/Events")
        .equals("events.0.title", "Cook-off")
        .equals("events.0.goal", 30);

    let ends = today
        .checked_add(jiff::Span::new().days(7))
        .unwrap()
        .to_string();
    let raid = |title: &str| {
        json!({"title": title, "species": "mossling", "level": 5, "health": 500,
               "ends_on": ends, "reward": {"kind": "chest", "key": "silver"}})
    };
    app.post("/raids")
        .with_cookies_from(&signed_in)
        .json(raid("The grey ghost"))
        .await
        .assert_redirect();
    // One raid at a time.
    app.post("/raids")
        .with_cookies_from(&signed_in)
        .json(raid("Another"))
        .await
        .assert_redirect();
    app.assert_database_count("hub_raids", 1).await;
    app.get("/raids")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .component("Hub/Raids")
        .equals("raids.0.title", "The grey ghost")
        .equals("raids.0.remaining", 500);
}
