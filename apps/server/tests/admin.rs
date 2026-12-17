//! The admin dashboard (#134): who may open it, what it counts, and banning and
//! deleting. Each test runs in a transaction that is never committed. Set
//! `TEST_DATABASE_URL`.

use std::sync::Arc;

use laravel::testing::prelude::*;

use app::HouseholdService;
use app::ServiceError;
use app::protocol::rest::{RegistrationMode, ServerSettings};
use app::protocol::task::{CreateTask, TaskSpace};
use app::repositories::admin::ListQuery;

async fn open_registration(chat: &HouseholdService, admin: &str) {
    chat.update_settings(
        admin,
        ServerSettings {
            registration: RegistrationMode::Open,
        },
    )
    .await
    .unwrap();
}

fn everything() -> ListQuery {
    ListQuery {
        search: String::new(),
        page: 1,
    }
}

#[laravel::test]
async fn only_the_admin_may_use_the_dashboard(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let admin = chat
        .register("root@example.org", "correct horse", None)
        .await
        .unwrap();
    open_registration(&chat, &admin.token).await;
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();

    for token in [ada.token.as_str(), "made up", ""] {
        assert!(matches!(
            chat.admin_overview(token, 30).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.admin_users(token, everything()).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.admin_households(token, everything()).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.admin_set_banned(token, 1, true).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.admin_delete_user(token, 1).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.admin_delete_household(token, 1).await,
            Err(ServiceError::NotFound)
        ));
    }

    // Signing in to the dashboard needs the admin account; anyone else gets
    // the answer for a wrong password.
    assert!(matches!(
        chat.admin_login("ada@example.org", "correct horse").await,
        Err(ServiceError::InvalidCredentials)
    ));
    chat.admin_login("root@example.org", "correct horse")
        .await
        .unwrap();
}

#[laravel::test]
async fn the_overview_and_the_lists_count_what_is_there(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let admin = chat
        .register("root@example.org", "correct horse", None)
        .await
        .unwrap();
    open_registration(&chat, &admin.token).await;
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    let bob = chat
        .register("bob@example.org", "correct horse", None)
        .await
        .unwrap();
    let home = chat
        .create_household(&ada.token, "The Lovelaces")
        .await
        .unwrap();
    chat.create_household(&bob.token, "Bob's flat")
        .await
        .unwrap();
    chat.create_task(
        &ada.token,
        CreateTask {
            key: app::protocol::Uuid::new_v4(),
            title: "Water the plants".into(),
            note: None,
            due: None,
            assignee: None,
            space: TaskSpace::Household(home.id),
            repeat: None,
        },
    )
    .await
    .unwrap();

    let overview = chat.admin_overview(&admin.token, 7).await.unwrap();
    assert_eq!(overview.days, 7);
    assert_eq!(overview.accounts, 3);
    assert_eq!(overview.households, 2);
    assert_eq!(overview.banned, 0);
    assert_eq!(overview.new_accounts.len(), 7);
    assert_eq!(
        overview.new_accounts.iter().map(|p| p.value).sum::<u64>(),
        3
    );
    assert_eq!(
        overview.new_households.iter().map(|p| p.value).sum::<u64>(),
        2
    );
    // Everyone who used the server today counts once.
    assert_eq!(overview.active_today, 3);
    assert_eq!(
        overview
            .content
            .iter()
            .find(|p| p.label == "tasks")
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        overview
            .household_sizes
            .iter()
            .map(|p| p.value)
            .sum::<u64>(),
        2
    );
    // A range that is not offered counts as 30 days.
    assert_eq!(chat.admin_overview(&admin.token, 5).await.unwrap().days, 30);

    let users = chat.admin_users(&admin.token, everything()).await.unwrap();
    assert_eq!(users.total, 3);
    assert_eq!(users.users.len(), 3);
    let found = chat
        .admin_users(
            &admin.token,
            ListQuery {
                search: "ada".into(),
                page: 1,
            },
        )
        .await
        .unwrap();
    assert_eq!(found.users.len(), 1);
    assert_eq!(found.users[0].households, ["The Lovelaces"]);
    assert!(!found.users[0].is_admin);

    let households = chat
        .admin_households(&admin.token, everything())
        .await
        .unwrap();
    assert_eq!(households.total, 2);
    let lovelace = households
        .households
        .iter()
        .find(|h| h.name == "The Lovelaces")
        .unwrap();
    assert_eq!((lovelace.members, lovelace.items), (1, 1));
    let detail = chat
        .admin_household(&admin.token, lovelace.id)
        .await
        .unwrap();
    assert_eq!(detail.members.len(), 1);
    assert!(detail.members[0].is_owner);
}

#[laravel::test]
async fn banning_ends_sessions_and_can_be_lifted(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let admin = chat
        .register("root@example.org", "correct horse", None)
        .await
        .unwrap();
    open_registration(&chat, &admin.token).await;
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    let id = ada.user.id.0;

    chat.admin_set_banned(&admin.token, id, true).await.unwrap();
    assert!(matches!(
        chat.authenticate(&ada.token).await,
        Err(ServiceError::Unauthorized)
    ));
    // The same answer as for a wrong password.
    assert!(matches!(
        chat.login("ada@example.org", "correct horse").await,
        Err(ServiceError::InvalidCredentials)
    ));
    assert_eq!(
        chat.admin_overview(&admin.token, 30).await.unwrap().banned,
        1
    );

    chat.admin_set_banned(&admin.token, id, false)
        .await
        .unwrap();
    chat.login("ada@example.org", "correct horse")
        .await
        .unwrap();

    // The admin can be neither banned nor deleted, by a direct request either.
    let admin_id = admin.user.id.0;
    assert!(matches!(
        chat.admin_set_banned(&admin.token, admin_id, true).await,
        Err(ServiceError::BadRequest)
    ));
    assert!(matches!(
        chat.admin_delete_user(&admin.token, admin_id).await,
        Err(ServiceError::BadRequest)
    ));
    chat.authenticate(&admin.token).await.unwrap();
}

#[laravel::test]
async fn deleting_an_account_cleans_up_its_households(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let admin = chat
        .register("root@example.org", "correct horse", None)
        .await
        .unwrap();
    open_registration(&chat, &admin.token).await;
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    let bob = chat
        .register("bob@example.org", "correct horse", None)
        .await
        .unwrap();

    // Ada is alone in one household and owns another with Bob.
    let alone = chat.create_household(&ada.token, "Alone").await.unwrap();
    let shared = chat.create_household(&ada.token, "Shared").await.unwrap();
    let invite = chat
        .create_household_invite(&ada.token, shared.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(&bob.token, &invite.token)
        .await
        .unwrap();

    chat.admin_delete_user(&admin.token, ada.user.id.0)
        .await
        .unwrap();
    assert!(matches!(
        chat.authenticate(&ada.token).await,
        Err(ServiceError::Unauthorized)
    ));
    assert!(matches!(
        chat.admin_household(&admin.token, alone.id).await,
        Err(ServiceError::Store(
            app::repositories::StoreError::NoSuchHousehold
        ))
    ));
    // Bob stays, and is the owner now.
    let detail = chat.admin_household(&admin.token, shared.id).await.unwrap();
    assert_eq!(detail.members.len(), 1);
    assert!(detail.members[0].is_owner);
    assert_eq!(detail.members[0].id, bob.user.id.0);

    chat.admin_delete_household(&admin.token, shared.id)
        .await
        .unwrap();
    assert_eq!(
        chat.admin_overview(&admin.token, 30)
            .await
            .unwrap()
            .households,
        0
    );
    assert!(matches!(
        chat.admin_delete_household(&admin.token, shared.id).await,
        Err(ServiceError::Store(
            app::repositories::StoreError::NoSuchHousehold
        ))
    ));
}

/// The pages and actions answer a stranger like a path that does not exist,
/// and the pages send them to the sign-in page.
#[laravel::test]
async fn the_pages_are_closed_to_everyone_but_the_admin(app: Application) {
    for path in [
        "/admin",
        "/admin/settings",
        "/admin/users",
        "/admin/households",
        "/admin/households/1",
        "/admin/online",
    ] {
        let reply = app.get(path).await;
        reply.assert_status(302);
    }
    app.get("/admin/login").await.assert_ok();
    app.put("/admin/settings/registration")
        .json(json!({"registration": "open"}))
        .await
        .assert_status(404);
    app.put("/admin/users/1/ban")
        .json(json!({"banned": true}))
        .await
        .assert_status(404);
    app.delete("/admin/users/1")
        .json(json!({"confirm": "x"}))
        .await
        .assert_status(404);
    app.delete("/admin/households/1")
        .json(json!({"confirm": "x"}))
        .await
        .assert_status(404);
    app.post("/admin/invites")
        .json(json!({}))
        .await
        .assert_status(404);
    app.put("/admin/online")
        .json(json!({"url": null, "domain": null, "email": null, "name": "Mine"}))
        .await
        .assert_status(404);
    app.delete("/admin/online").await.assert_status(404);
    app.put("/admin/online/instances/1/ban")
        .json(json!({"reason": "x"}))
        .await
        .assert_status(404);
    app.post("/admin/online/raids")
        .json(
            json!({"title": "Ghost", "species": "mossling", "level": 5, "health": 10,
                     "ends_on": "2099-01-01", "reward": {"kind": "chest", "key": "wooden"}}),
        )
        .await
        .assert_status(404);
}
