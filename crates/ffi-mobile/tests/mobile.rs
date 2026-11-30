//! The mobile facade, driven from Rust as a shell would drive it.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ffi_mobile::{
    Connection, HouseholdEvent, HouseholdObserver, HouseholdSnapshot, MobileApp, SecureStore,
    SecureStoreError,
};

#[derive(Default)]
struct Saved(Mutex<Option<String>>);

impl SecureStore for Saved {
    fn get(&self, _: String) -> Result<Option<String>, SecureStoreError> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn set(&self, _: String, value: String) -> Result<(), SecureStoreError> {
        *self.0.lock().unwrap() = Some(value);
        Ok(())
    }

    fn remove(&self, _: String) -> Result<(), SecureStoreError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

struct Forward(Sender<HouseholdSnapshot>);

impl HouseholdObserver for Forward {
    fn changed(&self, snapshot: HouseholdSnapshot) {
        let _ = self.0.send(snapshot);
    }
}

#[test]
fn a_saved_session_starts_connecting() {
    let store = Arc::new(Saved(Mutex::new(Some("token".into()))));
    // Nothing listens on port 9, so the attempt fails and is retried.
    let app = MobileApp::new(
        "http://127.0.0.1:9".into(),
        std::env::temp_dir()
            .join("ffi-mobile-test")
            .to_string_lossy()
            .into_owned(),
        store,
    )
    .unwrap();
    let (sender, snapshots) = channel();
    app.subscribe(Arc::new(Forward(sender)));
    assert_eq!(app.snapshot().connection, Connection::LoggedOut);

    app.dispatch(HouseholdEvent::Start);
    // A key the core never produced is ignored.
    app.dispatch(HouseholdEvent::RetryMessage { key: "junk".into() });
    loop {
        let snapshot = snapshots
            .recv_timeout(Duration::from_secs(10))
            .expect("a snapshot");
        if matches!(snapshot.connection, Connection::Reconnecting { .. }) {
            break;
        }
    }
    drop(app);
}
