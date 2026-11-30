//! One behavioural suite for every `Store`. The Postgres run needs
//! `TEST_DATABASE_URL` and is skipped without it.

use std::sync::Arc;

use protocol::rest::HistoryQuery;
use protocol::{ChannelId, Uuid};
use server_core::{HouseholdService, MemoryStore, ServiceConfig, ServiceError, Store, StoreError};

async fn suite(store: Arc<dyn Store>, config: ServiceConfig) {
    let chat = HouseholdService::new(store.clone(), config.clone())
        .await
        .unwrap();
    let ada = chat.login("ada").await.unwrap();
    let again = chat.login(" ada ").await.unwrap();
    assert_eq!(ada.user, again.user);
    assert_ne!(ada.token, again.token);
    assert_eq!(chat.authenticate(&ada.token).await.unwrap(), ada.user);
    assert!(matches!(
        chat.authenticate("nope").await,
        Err(ServiceError::Unauthorized)
    ));
    assert!(matches!(
        chat.login("  ").await,
        Err(ServiceError::BadUsername)
    ));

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
