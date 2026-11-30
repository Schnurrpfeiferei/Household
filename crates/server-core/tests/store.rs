//! One behavioural suite for every `Store`. The Postgres run needs
//! `TEST_DATABASE_URL` and is skipped without it.

use std::sync::Arc;

use protocol::rest::{HistoryQuery, RegistrationMode, ServerSettings};
use protocol::{ChannelId, Uuid};
use server_core::{HouseholdService, MemoryStore, ServiceConfig, ServiceError, Store, StoreError};

async fn suite(store: Arc<dyn Store>, config: ServiceConfig) {
    let chat = HouseholdService::new(store.clone(), config.clone())
        .await
        .unwrap();
    let ada = chat
        .register(" Ada@Example.org ", "correct horse")
        .await
        .unwrap();
    assert!(ada.is_admin, "the first account is the admin");
    assert_eq!(ada.user.name, "ada");
    let again = chat
        .login("ada@example.org", "correct horse")
        .await
        .unwrap();
    assert_eq!(ada.user, again.user);
    assert_ne!(ada.token, again.token);
    assert_eq!(chat.authenticate(&ada.token).await.unwrap(), ada.user);
    assert!(matches!(
        chat.authenticate("nope").await,
        Err(ServiceError::Unauthorized)
    ));

    // Wrong password and unknown email are the same answer.
    assert!(matches!(
        chat.login("ada@example.org", "wrong password").await,
        Err(ServiceError::InvalidCredentials)
    ));
    assert!(matches!(
        chat.login("nobody@example.org", "correct horse").await,
        Err(ServiceError::InvalidCredentials)
    ));
    assert!(matches!(
        chat.register("bad", "correct horse").await,
        Err(ServiceError::InvalidEmail)
    ));
    assert!(matches!(
        chat.register("b@example.org", "short").await,
        Err(ServiceError::WeakPassword)
    ));

    // Registration follows the setting, which only the admin sees and changes.
    assert!(matches!(
        chat.register("bob@example.org", "hunter2hunter2").await,
        Err(ServiceError::Store(StoreError::RegistrationClosed))
    ));
    assert_eq!(
        chat.settings(&ada.token).await.unwrap().registration,
        RegistrationMode::Invite
    );
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = chat
        .register("bob@example.org", "hunter2hunter2")
        .await
        .unwrap();
    assert!(!bob.is_admin);
    assert!(matches!(
        chat.register("BOB@example.org", "hunter2hunter2").await,
        Err(ServiceError::Store(StoreError::EmailTaken))
    ));
    for token in [bob.token.as_str(), "nope"] {
        assert!(matches!(
            chat.settings(token).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.update_settings(
                token,
                ServerSettings {
                    registration: RegistrationMode::Invite
                }
            )
            .await,
            Err(ServiceError::NotFound)
        ));
    }
    assert_eq!(
        chat.settings(&ada.token).await.unwrap().registration,
        RegistrationMode::Open
    );

    // Signing out ends the session. Changing the password ends the others.
    chat.logout(&bob.token).await.unwrap();
    assert!(chat.authenticate(&bob.token).await.is_err());
    let first = chat
        .login("bob@example.org", "hunter2hunter2")
        .await
        .unwrap();
    let second = chat
        .login("bob@example.org", "hunter2hunter2")
        .await
        .unwrap();
    assert!(matches!(
        chat.change_password(&first.token, "wrong password", "another password")
            .await,
        Err(ServiceError::InvalidCredentials)
    ));
    chat.change_password(&first.token, "hunter2hunter2", "another password")
        .await
        .unwrap();
    assert!(chat.authenticate(&first.token).await.is_ok());
    assert!(chat.authenticate(&second.token).await.is_err());
    assert!(
        chat.login("bob@example.org", "hunter2hunter2")
            .await
            .is_err()
    );
    chat.login("bob@example.org", "another password")
        .await
        .unwrap();

    let channels = chat.channels().await.unwrap();
    let names: Vec<_> = channels.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, server_core::DEFAULT_CHANNELS);
    let general = channels[0].id;
    let random = channels[1].id;

    let mut live = chat.subscribe(None).await.unwrap().live;
    let send = |channel, text: &str, nonce| {
        chat.send(
            ada.user.clone(),
            channel,
            text.to_owned(),
            Uuid::from_u128(nonce),
        )
    };
    assert_eq!(send(general, "one", 1).await.unwrap(), 1);
    assert_eq!(send(random, "two", 2).await.unwrap(), 2);
    // A duplicate nonce returns the original and broadcasts nothing.
    assert_eq!(send(general, "one", 1).await.unwrap(), 1);
    assert!(matches!(
        send(ChannelId(999), "lost", 3).await,
        Err(ServiceError::Store(StoreError::UnknownChannel))
    ));
    assert!(matches!(
        send(general, "   ", 4).await,
        Err(ServiceError::EmptyMessage)
    ));
    // The failed insert consumed no sequence number.
    assert_eq!(send(general, "three", 5).await.unwrap(), 3);
    for expected in 1..=3 {
        assert_eq!(live.recv().await.unwrap().seq, expected);
    }
    assert!(live.is_empty());

    let query = |before, limit| HistoryQuery {
        before,
        limit: Some(limit),
    };
    let page = chat.history(general, query(None, 1)).await.unwrap();
    assert_eq!(page.messages[0].msg.text, "three");
    assert!(page.has_more);
    let page = chat.history(general, query(Some(3), 10)).await.unwrap();
    assert_eq!(page.messages.len(), 1);
    assert_eq!(page.messages[0].msg.author, ada.user);
    assert!(!page.has_more);

    let resumed = chat.subscribe(Some(1)).await.unwrap();
    assert_eq!(resumed.head, 3);
    let replay: Vec<_> = resumed.replay.unwrap().iter().map(|e| e.seq).collect();
    assert_eq!(replay, [2, 3]);
    // A position from the future, such as after a database reset.
    assert!(chat.subscribe(Some(9)).await.unwrap().replay.is_none());

    // A new service over the same store carries on from the stored head.
    let restarted = HouseholdService::new(
        store,
        ServiceConfig {
            replay_limit: 1,
            ..config
        },
    )
    .await
    .unwrap();
    assert_eq!(
        restarted
            .subscribe(Some(2))
            .await
            .unwrap()
            .replay
            .unwrap()
            .len(),
        1
    );
    assert!(restarted.subscribe(Some(1)).await.unwrap().replay.is_none());
    assert_eq!(restarted.authenticate(&ada.token).await.unwrap(), ada.user);
}

#[tokio::test]
async fn memory_store() {
    suite(Arc::new(MemoryStore::default()), ServiceConfig::default()).await;
}

#[cfg(feature = "postgres")]
#[tokio::test]
async fn postgres_store() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipped: TEST_DATABASE_URL is not set");
        return;
    };
    let schema = format!("test_{}", Uuid::new_v4().simple());
    let store = server_core::PostgresStore::connect_in_schema(&url, &schema)
        .await
        .unwrap();
    suite(Arc::new(store), ServiceConfig::default()).await;
}

#[tokio::test]
async fn sessions_expire() {
    let config = ServiceConfig {
        session_ttl: std::time::Duration::from_millis(50),
        ..ServiceConfig::default()
    };
    let chat = HouseholdService::new(Arc::new(MemoryStore::default()), config)
        .await
        .unwrap();
    let ada = chat
        .register("ada@example.org", "correct horse")
        .await
        .unwrap();
    assert!(chat.authenticate(&ada.token).await.is_ok());
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(matches!(
        chat.authenticate(&ada.token).await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn simultaneous_first_registrations_make_one_admin() {
    let chat = HouseholdService::new(Arc::new(MemoryStore::default()), ServiceConfig::default())
        .await
        .unwrap();
    let tries = (0..8).map(|i| {
        let chat = chat.clone();
        tokio::spawn(async move {
            chat.register(&format!("u{i}@example.org"), "correct horse")
                .await
        })
    });
    let results = futures_collect(tries).await;
    assert_eq!(
        results
            .iter()
            .filter(|r| r.as_ref().is_ok_and(|a| a.is_admin))
            .count(),
        1
    );
}

async fn futures_collect<T>(handles: impl Iterator<Item = tokio::task::JoinHandle<T>>) -> Vec<T> {
    let mut out = Vec::new();
    for handle in handles {
        out.push(handle.await.unwrap());
    }
    out
}
