//! Towns (#314) over the REST API, on the real application.

use std::sync::Arc;

use laravel::testing::prelude::*;

use app::HouseholdService;
use app::protocol::rest::{RegistrationMode, ServerSettings};

async fn register(app: &Application, email: &str) -> String {
    let reply = app
        .post("/api/register")
        .json(json!({"email": email, "password": "correct horse"}))
        .await;
    reply.assert_ok();
    reply.json()["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn a_new_town_has_the_starter_decorations(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let reply = app.get("/api/town").token(&token).await;
    reply.assert_ok();
    let town = reply.json();
    assert!(town["layout"]["pieces"].as_array().unwrap().len() >= 20);
    assert!(town["catalog"].as_array().unwrap().len() >= 30);
    assert_eq!(town["max"], 300);
    assert!(
        town["catalog"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["key"] == "house_windmill" && c["group"] == "houses")
    );
}

#[laravel::test]
async fn a_town_is_kept_per_person_and_checked(app: Application) {
    let ada = register(&app, "ada@example.org").await;
    // The first person is the admin; opening registration lets a second one in.
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    chat.update_settings(
        &ada,
        ServerSettings {
            registration: RegistrationMode::Open,
        },
    )
    .await
    .unwrap();
    let bob = register(&app, "bob@example.org").await;
    let layout = json!({"pieces": [
        {"piece": "bench", "x": 1.5, "z": -2.25, "turn": 3},
        {"piece": "house_mushroom", "x": -30.0, "z": 12.0, "turn": 0}
    ]});
    app.put("/api/town")
        .token(&ada)
        .json(layout.clone())
        .await
        .assert_ok();
    assert_eq!(
        app.get("/api/town").token(&ada).await.json()["layout"],
        layout
    );
    // Bob's town is still the starter town.
    assert_ne!(
        app.get("/api/town").token(&bob).await.json()["layout"],
        layout
    );

    // An unknown piece, a piece off the island, a wrong turn, too many pieces.
    let many: Vec<_> = (0..301)
        .map(|_| json!({"piece": "rock", "x": 0.0, "z": 0.0, "turn": 0}))
        .collect();
    for bad in [
        json!({"pieces": [{"piece": "castle", "x": 0.0, "z": 0.0, "turn": 0}]}),
        json!({"pieces": [{"piece": "bench", "x": 500.0, "z": 0.0, "turn": 0}]}),
        json!({"pieces": [{"piece": "bench", "x": 0.0, "z": 0.0, "turn": 9}]}),
        json!({"pieces": many}),
    ] {
        assert_eq!(
            app.put("/api/town")
                .token(&ada)
                .json(bad)
                .await
                .status()
                .as_u16(),
            400
        );
    }
    assert_eq!(app.get("/api/town").await.status().as_u16(), 401);
}
