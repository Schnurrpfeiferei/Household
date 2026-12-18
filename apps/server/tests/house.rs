//! Houses (#257) over the REST API and the service, on the real application.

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

async fn house(app: &Application, token: &str) -> serde_json::Value {
    let reply = app.get("/api/house").token(token).await;
    reply.assert_ok();
    reply.json()
}

async fn put(app: &Application, token: &str, layout: serde_json::Value) -> u16 {
    app.put("/api/house")
        .token(token)
        .json(layout)
        .await
        .status()
        .as_u16()
}

async fn craft(app: &Application, token: &str, piece: &str) -> (u16, serde_json::Value) {
    let reply = app
        .post("/api/house/craft")
        .token(token)
        .json(json!({"piece": piece}))
        .await;
    (reply.status().as_u16(), reply.json())
}

async fn gather(app: &Application, token: &str, spot: &str, item: &str) {
    app.post("/api/world/gather")
        .token(token)
        .json(json!({"spot": spot, "item": item}))
        .await
        .assert_ok();
}

fn owned(house: &serde_json::Value, piece: &str) -> u64 {
    house["owned"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["piece"] == piece)
        .map_or(0, |o| o["count"].as_u64().unwrap())
}

#[laravel::test]
async fn a_new_person_moves_into_a_furnished_room(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let first = house(&app, &token).await;
    assert_eq!(first["room"], 12);
    assert_eq!(first["layout"]["wallpaper"], "cream");
    assert!(first["layout"]["pieces"].as_array().unwrap().len() >= 5);
    assert_eq!(owned(&first, "chair"), 2);
    assert!(first["catalog"].as_array().unwrap().len() >= 20);
    // Reading again changes nothing.
    assert_eq!(house(&app, &token).await, first);
}

#[laravel::test]
async fn a_layout_is_kept_and_checked(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let layout = json!({
        "wallpaper": "mint",
        "floor": "birch",
        "pieces": [
            {"piece": "bed_single", "x": 6, "z": 5, "turn": 0},
            {"piece": "rug_round", "x": 0, "z": 0, "turn": 0},
            {"piece": "table_round", "x": 0, "z": 0, "turn": 0}
        ]
    });
    assert_eq!(put(&app, &token, layout.clone()).await, 200);
    assert_eq!(house(&app, &token).await["layout"], layout);

    // Outside the room, on top of another piece, an unknown colour.
    let bad = [
        json!({"wallpaper": "mint", "floor": "birch", "pieces": [{"piece": "bed_single", "x": 11, "z": 0, "turn": 0}]}),
        json!({"wallpaper": "mint", "floor": "birch", "pieces": [{"piece": "chair", "x": 1, "z": 1, "turn": 0}, {"piece": "table_round", "x": 0, "z": 0, "turn": 0}]}),
        json!({"wallpaper": "gold", "floor": "birch", "pieces": []}),
    ];
    for layout in bad {
        assert_eq!(put(&app, &token, layout).await, 400);
    }
}

#[laravel::test]
async fn the_home_is_furnished_freely(app: Application) {
    let token = register(&app, "ada@example.org").await;
    // Nobody starts with a sofa or a fish tank, and they can be placed anyway.
    let layout = json!({
        "wallpaper": "sky",
        "floor": "oak",
        "pieces": [
            {"piece": "sofa", "x": 0, "z": 0, "turn": 0},
            {"piece": "sofa", "x": 0, "z": 1, "turn": 0},
            {"piece": "fish_tank", "x": 10, "z": 11, "turn": 0}
        ]
    });
    assert_eq!(put(&app, &token, layout.clone()).await, 200);
    assert_eq!(house(&app, &token).await["layout"], layout);
}

#[laravel::test]
async fn crafting_takes_from_the_pocket(app: Application) {
    let token = register(&app, "ada@example.org").await;
    let (status, reply) = craft(&app, &token, "table_round").await;
    assert_eq!(status, 409);
    assert_eq!(reply["code"], "not_enough_materials");

    for n in 0..4 {
        gather(&app, &token, &format!("wood:{n}"), "wood").await;
    }
    let (status, reply) = craft(&app, &token, "table_round").await;
    assert_eq!(status, 200);
    assert_eq!(owned(&reply["house"], "table_round"), 2);
    let wood = reply["pocket"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item"] == "wood")
        .unwrap();
    assert_eq!(wood["count"], 1);

    // One wood left is not enough for another: nothing is taken.
    assert_eq!(craft(&app, &token, "table_round").await.0, 409);
    assert_eq!(craft(&app, &token, "throne").await.0, 400);
}

#[laravel::test]
async fn household_members_visit_each_other(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    chat.update_settings(
        &ada.token,
        ServerSettings {
            registration: RegistrationMode::Open,
        },
    )
    .await
    .unwrap();
    let bob = chat
        .register("bob@example.org", "correct horse", None)
        .await
        .unwrap();
    let cy = chat
        .register("cy@example.org", "correct horse", None)
        .await
        .unwrap();
    let home = chat.create_household(&ada.token, "Home").await.unwrap();
    let invite = chat
        .create_household_invite(&ada.token, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(&bob.token, &invite.token)
        .await
        .unwrap();

    let reply = app
        .get(format!("/api/houses/{}", ada.user.id.0))
        .token(&bob.token)
        .await;
    reply.assert_ok();
    assert_eq!(reply.json()["layout"]["wallpaper"], "cream");
    // Someone who shares no household cannot look in.
    let reply = app
        .get(format!("/api/houses/{}", ada.user.id.0))
        .token(&cy.token)
        .await;
    assert_eq!(reply.status().as_u16(), 404);
}
