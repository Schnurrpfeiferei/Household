//! The core's behaviour against fake platform implementations.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_core::{
    AdminView, Appearance, ConnectionState, DeliveryStatus, Destination, Event, Language, Observer,
    RegistrationMode, ViewModel,
};
use common::*;
use platform::memory::MemoryStore;
use protocol::{ClientMsg, ErrorCode, PROTOCOL_VERSION, Sequenced, ServerMsg, User, UserId, Uuid};

fn bob() -> User {
    User {
        id: UserId(2),
        name: "bob".into(),
    }
}

fn texts(vm: &ViewModel) -> Vec<&str> {
    vm.messages.iter().map(|m| m.text.as_str()).collect()
}

fn created(seq: u64, text: &str) -> ServerMsg {
    ServerMsg::MessageCreated {
        seq,
        msg: message(seq, GENERAL, bob(), text, Uuid::from_u128(seq.into())),
    }
}

fn sent(frames: &[ClientMsg]) -> Vec<(String, Uuid)> {
    frames
        .iter()
        .filter_map(|f| match f {
            ClientMsg::Send { text, nonce, .. } => Some((text.clone(), *nonce)),
            _ => None,
        })
        .collect()
}

fn send(h: &mut Harness, text: &str) {
    h.dispatch(Event::SendMessage {
        channel: GENERAL,
        text: text.into(),
    });
}

#[test]
fn login_connects_and_loads_the_first_channel() {
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    assert_eq!(h.view().connection, ConnectionState::LoggedOut);

    h.http.history.lock().unwrap().push(Sequenced {
        seq: 4,
        msg: message(4, GENERAL, bob(), "earlier", Uuid::from_u128(4)),
    });
    h.dispatch(Event::Login {
        email: "  ada@example.org ".into(),
        password: "correct horse".into(),
    });
    let mut server = h.accept();
    assert_eq!(server.url, "ws://test/ws");
    assert_eq!(
        server.received(),
        [ClientMsg::Hello {
            token: "secret".into(),
            version: PROTOCOL_VERSION,
            resume_from: None,
        }]
    );
    assert_eq!(h.view().connection, ConnectionState::Connecting);
    assert_eq!(h.keychain.peek("session_token").as_deref(), Some("secret"));

    h.server_send(
        &server,
        ServerMsg::Ready {
            user: me(),
            seq: 4,
            resumed: false,
            is_admin: true,
        },
    );
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::Online);
    assert_eq!(vm.me.as_ref().unwrap().name, "ada");
    assert_eq!(vm.selected_channel, Some(GENERAL));
    assert_eq!(vm.channels.len(), 2);
    assert_eq!(texts(&vm), ["earlier"]);
    assert!(!vm.loading);
    let requests = h.http.requests.lock().unwrap();
    assert_eq!(requests[1].bearer.as_deref(), Some("secret"));
}

#[test]
fn init_restores_a_saved_session() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let mut h = Harness::with(config(), keychain);
    h.dispatch(Event::Init);
    let mut server = h.accept();
    assert!(matches!(
        &server.received()[..],
        [ClientMsg::Hello { token, .. }] if token == "saved"
    ));
}

#[test]
fn a_send_goes_from_sending_to_sent_to_sequenced() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    h.dispatch(Event::SetDraft { text: "hi".into() });
    assert_eq!(h.view().draft, "hi");
    let revision = h.view().draft_revision;

    send(&mut h, "  hi  ");
    let vm = h.view();
    assert_eq!(vm.draft, "");
    assert!(vm.draft_revision > revision);
    assert_eq!(vm.messages[0].status, DeliveryStatus::Sending);
    let (text, nonce) = sent(&server.received()).remove(0);
    assert_eq!(text, "hi");

    h.server_send(&server, ServerMsg::Ack { nonce, seq: 1 });
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Sent);
    assert_eq!(h.view().messages[0].seq, None);

    let msg = message(1, GENERAL, me(), "hi", nonce);
    h.server_send(&server, ServerMsg::MessageCreated { seq: 1, msg });
    let vm = h.view();
    assert_eq!(vm.messages.len(), 1);
    assert_eq!(vm.messages[0].seq, Some(1));
    assert!(vm.messages[0].mine);
}

#[test]
fn reconnect_resumes_and_resends_with_the_same_nonce() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    h.server_send(&server, created(1, "one"));
    send(&mut h, "unconfirmed");
    let first = sent(&server.received());

    server.close();
    h.settle();
    assert_eq!(
        h.view().connection,
        ConnectionState::Reconnecting { attempt: 1 }
    );
    assert_eq!(h.connection_count(), 0, "waits before reconnecting");

    h.advance(Duration::from_secs(1));
    let mut server = h.accept();
    assert!(matches!(
        server.received()[..],
        [ClientMsg::Hello {
            resume_from: Some(1),
            ..
        }]
    ));

    h.server_send(
        &server,
        ServerMsg::Ready {
            user: me(),
            seq: 2,
            resumed: true,
            is_admin: true,
        },
    );
    assert_eq!(sent(&server.received()), first);

    h.server_send(&server, created(2, "two"));
    assert_eq!(texts(&h.view()), ["one", "two", "unconfirmed"]);
}

#[test]
fn backoff_grows_while_the_server_is_unreachable() {
    let mut h = Harness::new();
    let server = h.online(0);
    *h.socket.refuse.lock().unwrap() = true;
    server.close();
    h.settle();
    for attempt in 2..=4 {
        h.advance(Duration::from_secs(8));
        assert_eq!(
            h.view().connection,
            ConnectionState::Reconnecting { attempt }
        );
    }
    *h.socket.refuse.lock().unwrap() = false;
    h.advance(Duration::from_secs(8));
    assert_eq!(h.connection_count(), 1);
}

#[test]
fn a_message_written_offline_is_sent_after_the_handshake() {
    let mut h = Harness::new();
    let server = h.online(0);
    server.close();
    h.settle();
    send(&mut h, "later");
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Sending);

    h.advance(Duration::from_secs(1));
    let mut server = h.accept();
    assert_eq!(server.received().len(), 1, "nothing before Ready");
    h.server_send(
        &server,
        ServerMsg::Ready {
            user: me(),
            seq: 0,
            resumed: true,
            is_admin: true,
        },
    );
    assert_eq!(sent(&server.received()).len(), 1);
}

#[test]
fn a_rejected_send_can_be_retried_or_discarded() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    send(&mut h, "spam");
    let (_, nonce) = sent(&server.received()).remove(0);
    let rejection = ServerMsg::Error {
        code: ErrorCode::RateLimited,
        nonce: Some(nonce),
    };
    h.server_send(&server, rejection.clone());
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Failed);
    assert!(h.view().error.is_some());

    h.dispatch(Event::RetryMessage { nonce });
    assert_eq!(sent(&server.received()), [("spam".to_owned(), nonce)]);

    h.server_send(&server, rejection);
    h.dispatch(Event::DiscardMessage { nonce });
    assert!(h.view().messages.is_empty());
}

#[test]
fn a_failed_resume_reloads_history() {
    let mut h = Harness::new();
    let server = h.online(0);
    h.server_send(&server, created(1, "stale"));
    server.close();
    h.settle();

    h.http.history.lock().unwrap().push(Sequenced {
        seq: 90,
        msg: message(90, GENERAL, bob(), "fresh", Uuid::from_u128(90)),
    });
    h.advance(Duration::from_secs(1));
    let server = h.accept();
    h.server_send(
        &server,
        ServerMsg::Ready {
            user: me(),
            seq: 90,
            resumed: false,
            is_admin: true,
        },
    );
    assert_eq!(texts(&h.view()), ["fresh"]);
}

#[test]
fn version_mismatch_stops_reconnecting() {
    let mut h = Harness::new();
    h.dispatch(Event::Login {
        email: "ada@example.org".into(),
        password: "correct horse".into(),
    });
    let mut server = h.accept();
    h.server_send(
        &server,
        ServerMsg::Error {
            code: ErrorCode::VersionMismatch,
            nonce: None,
        },
    );
    server.close();
    h.settle();
    assert_eq!(h.view().connection, ConnectionState::UpdateRequired);
    assert!(server.is_abandoned());

    h.advance(Duration::from_secs(120));
    h.dispatch(Event::Foreground);
    assert_eq!(h.connection_count(), 0);
    assert_eq!(h.view().connection, ConnectionState::UpdateRequired);
}

#[test]
fn an_expired_session_signs_out() {
    let mut h = Harness::new();
    let server = h.online(0);
    h.server_send(
        &server,
        ServerMsg::Error {
            code: ErrorCode::Unauthorized,
            nonce: None,
        },
    );
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::LoggedOut);
    assert!(vm.channels.is_empty() && vm.me.is_none() && vm.error.is_some());
    assert_eq!(vm.last_email, "ada@example.org");
    assert_eq!(h.keychain.peek("session_token"), None);
}

#[test]
fn a_rest_401_signs_out() {
    let mut h = Harness::new();
    h.dispatch(Event::Login {
        email: "ada@example.org".into(),
        password: "correct horse".into(),
    });
    let server = h.accept();
    *h.http.force_status.lock().unwrap() = Some(401);
    h.server_send(
        &server,
        ServerMsg::Ready {
            user: me(),
            seq: 0,
            resumed: false,
            is_admin: true,
        },
    );
    assert_eq!(h.view().connection, ConnectionState::LoggedOut);
}

#[test]
fn a_failed_login_reports_an_error() {
    let mut h = Harness::new();
    *h.http.force_status.lock().unwrap() = Some(500);
    h.dispatch(Event::Login {
        email: "ada@example.org".into(),
        password: "correct horse".into(),
    });
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::LoggedOut);
    assert!(vm.error.unwrap().contains("500"));
}

#[test]
fn background_closes_the_socket_and_foreground_reopens_it() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    h.dispatch(Event::Background);
    assert_eq!(h.view().connection, ConnectionState::Offline);
    assert!(server.is_abandoned());
    h.advance(Duration::from_secs(120));
    assert_eq!(h.connection_count(), 0);

    h.dispatch(Event::Foreground);
    let mut server = h.accept();
    assert!(matches!(
        server.received()[..],
        [ClientMsg::Hello {
            resume_from: Some(0),
            ..
        }]
    ));
}

#[test]
fn foreground_replaces_a_socket_that_looks_alive() {
    let mut h = Harness::new();
    let mut old = h.online(0);
    h.dispatch(Event::Foreground);
    assert!(old.is_abandoned());
    assert_eq!(h.connection_count(), 1);
}

#[test]
fn a_silent_server_is_reconnected() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    // Pings keep flowing while the server answers.
    for _ in 0..5 {
        h.advance(Duration::from_secs(10));
        h.server_send(&server, ServerMsg::Pong);
    }
    assert_eq!(h.view().connection, ConnectionState::Online);

    for _ in 0..3 {
        h.advance(Duration::from_secs(10));
    }
    assert_eq!(
        h.view().connection,
        ConnectionState::Reconnecting { attempt: 1 }
    );
    assert!(server.is_abandoned());
}

#[test]
fn older_history_is_fetched_page_by_page() {
    let mut h = Harness::new();
    for seq in 1..=8 {
        h.http.history.lock().unwrap().push(Sequenced {
            seq,
            msg: message(
                seq,
                GENERAL,
                bob(),
                &seq.to_string(),
                Uuid::from_u128(seq.into()),
            ),
        });
    }
    let _server = h.online(8);
    assert_eq!(texts(&h.view()), ["6", "7", "8"]);
    assert!(h.view().has_older);

    h.dispatch(Event::LoadOlder);
    assert_eq!(texts(&h.view()), ["3", "4", "5", "6", "7", "8"]);
    h.dispatch(Event::LoadOlder);
    assert_eq!(h.view().messages.len(), 8);
    assert!(!h.view().has_older);

    h.dispatch(Event::SetWindow {
        skip_newest: 2,
        limit: 2,
    });
    let vm = h.view();
    assert_eq!(texts(&vm), ["5", "6"]);
    assert!(vm.has_older && vm.has_newer);
}

#[test]
fn unread_counts_and_drafts_are_per_channel() {
    let mut h = Harness::new();
    let server = h.online(0);
    h.dispatch(Event::SetDraft {
        text: "for general".into(),
    });
    let msg = message(1, RANDOM, bob(), "psst", Uuid::from_u128(1));
    h.server_send(&server, ServerMsg::MessageCreated { seq: 1, msg });
    assert_eq!(h.view().channels[1].unread, 1);

    h.dispatch(Event::SelectChannel { channel: RANDOM });
    let vm = h.view();
    assert_eq!(vm.channels[1].unread, 0);
    assert_eq!(vm.draft, "");
    assert_eq!(texts(&vm), ["psst"]);
    assert_eq!(h.store.peek("selected_channel").as_deref(), Some("2"));

    h.dispatch(Event::SelectChannel { channel: GENERAL });
    assert_eq!(h.view().draft, "for general");
}

#[derive(Default)]
struct Recorder(Mutex<Vec<ViewModel>>);

impl Observer for Recorder {
    fn changed(&self, vm: ViewModel) {
        self.0.lock().unwrap().push(vm);
    }
}

#[test]
fn observers_get_the_current_view_then_each_change_once() {
    let mut h = Harness::new();
    let recorder = Arc::new(Recorder::default());
    h.app.subscribe(recorder.clone());
    h.settle();
    assert_eq!(recorder.0.lock().unwrap().len(), 1);

    // Changes nothing, so observers hear nothing.
    h.dispatch(Event::DismissError);
    assert_eq!(recorder.0.lock().unwrap().len(), 1);

    h.online(0);
    let seen = recorder.0.lock().unwrap();
    assert!(seen.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(seen.last(), Some(&h.view()));
}

#[test]
fn dropping_the_app_closes_the_socket() {
    let mut h = Harness::new();
    let mut server = h.online(0);
    drop(std::mem::replace(&mut h.app, Harness::new().app));
    h.settle();
    assert!(server.is_abandoned());
}

/// The JSON that crosses the wasm boundary. `apps/web/src/types.ts` mirrors it.
#[test]
fn appearance_is_restored_after_a_restart() {
    let mut first = Harness::new();
    first.dispatch(Event::SetAppearance {
        appearance: Appearance::Dark,
    });
    assert_eq!(first.view().appearance, Appearance::Dark);

    let mut second = Harness::with_stores(config(), MemoryStore::default(), first.store.clone());
    second.dispatch(Event::Init);
    assert_eq!(second.view().appearance, Appearance::Dark);
}

#[test]
fn signing_out_returns_to_today_and_keeps_the_appearance() {
    let mut h = Harness::new();
    h.online(0);
    h.dispatch(Event::SetAppearance {
        appearance: Appearance::Light,
    });
    h.dispatch(Event::Navigate {
        to: Destination::Money,
    });
    assert_eq!(h.view().destination, Destination::Money);

    h.dispatch(Event::Logout);
    assert_eq!(h.view().destination, Destination::Today);
    assert_eq!(h.view().appearance, Appearance::Light);
}

fn device_languages(languages: &[&str]) -> Event {
    Event::SetDeviceLanguages {
        languages: languages.iter().map(|tag| (*tag).to_owned()).collect(),
    }
}

#[test]
fn the_device_language_is_used_until_one_is_chosen() {
    let mut h = Harness::new();
    assert_eq!(h.view().language, Language::En);
    h.dispatch(device_languages(&["pt-BR", "it-CH", "de"]));
    assert_eq!(h.view().language, Language::It);
    assert_eq!(h.view().chosen_language, None);

    h.dispatch(Event::ChooseLanguage {
        language: Some(Language::Fr),
    });
    h.dispatch(device_languages(&["de"]));
    assert_eq!(h.view().language, Language::Fr);

    h.dispatch(Event::ChooseLanguage { language: None });
    assert_eq!(h.view().language, Language::De);

    h.dispatch(device_languages(&["ja"]));
    assert_eq!(h.view().language, Language::En);
}

#[test]
fn a_chosen_language_is_remembered_after_a_restart() {
    let mut first = Harness::new();
    first.dispatch(Event::ChooseLanguage {
        language: Some(Language::Es),
    });

    let mut second = Harness::with_stores(config(), MemoryStore::default(), first.store.clone());
    second.dispatch(device_languages(&["de"]));
    second.dispatch(Event::Init);
    assert_eq!(second.view().language, Language::Es);
    assert_eq!(second.view().chosen_language, Some(Language::Es));

    // Following the device again is remembered too.
    second.dispatch(Event::ChooseLanguage { language: None });
    let mut third = Harness::with_stores(config(), MemoryStore::default(), second.store.clone());
    third.dispatch(device_languages(&["de"]));
    third.dispatch(Event::Init);
    assert_eq!(third.view().language, Language::De);
}

#[test]
fn the_core_s_own_text_follows_a_change_of_language() {
    let mut h = Harness::new();
    *h.http.force_status.lock().unwrap() = Some(500);
    h.dispatch(Event::Login {
        email: "ada@example.org".into(),
        password: "correct horse".into(),
    });
    let english = h.view();
    assert!(!english.status.is_empty());

    h.dispatch(Event::ChooseLanguage {
        language: Some(Language::De),
    });
    let german = h.view();
    assert_ne!(german.status, english.status);
    assert_ne!(german.error, english.error);
    // The detail is kept in every language.
    assert!(german.error.unwrap().contains("500"));
}

#[test]
fn json_shape_matches_the_web_types() {
    let mut h = Harness::new();
    let server = h.online(0);
    h.server_send(&server, created(1, "x"));
    let vm = serde_json::to_value(h.view()).unwrap();
    assert_eq!(
        vm,
        serde_json::json!({
            "connection": {"kind": "online"},
            "destination": "today",
            "not_found": false,
            "address": "/",
            "admin": {"registration": null, "loading": false, "saving": false},
            "appearance": "system",
            "language": "en",
            "chosen_language": null,
            "status": "Online",
            "me": {"id": 1, "name": "ada"},
            "last_email": "ada@example.org",
            "channels": [
                {"id": 1, "name": "general", "selected": true, "unread": 0},
                {"id": 2, "name": "random", "selected": false, "unread": 0},
            ],
            "selected_channel": 1,
            "messages": [{
                "key": "00000000-0000-0000-0000-000000000001",
                "author": "bob",
                "text": "x",
                "sent_at_ms": 1,
                "mine": false,
                "status": "sent",
                "seq": 1,
            }],
            "has_older": false,
            "has_newer": false,
            "loading": false,
            "draft": "",
            "draft_revision": 1,
            "error": null,
            "info": null,
            "changing_password": false,
        })
    );
    let event: Event =
        serde_json::from_str(r#"{"type":"send_message","channel":1,"text":"y"}"#).unwrap();
    assert_eq!(
        event,
        Event::SendMessage {
            channel: GENERAL,
            text: "y".into()
        }
    );
    let event: Event =
        serde_json::from_str(r#"{"type":"set_registration","registration":"open"}"#).unwrap();
    assert_eq!(
        event,
        Event::SetRegistration {
            registration: RegistrationMode::Open
        }
    );
    let event: Event = serde_json::from_str(r#"{"type":"open_address","path":"/admin"}"#).unwrap();
    assert_eq!(
        event,
        Event::OpenAddress {
            path: "/admin".into()
        }
    );
    let event: Event =
        serde_json::from_str(r#"{"type":"choose_language","language":"de"}"#).unwrap();
    assert_eq!(
        event,
        Event::ChooseLanguage {
            language: Some(Language::De)
        }
    );
}

#[test]
fn a_wrong_current_password_keeps_the_session() {
    let mut h = Harness::new();
    let server = h.online(0);
    *h.http.force_status.lock().unwrap() = Some(401);
    *h.http.force_body.lock().unwrap() =
        r#"{"code":"invalid_credentials","message":"wrong email or password"}"#.into();
    h.dispatch(Event::ChangePassword {
        current_password: "wrong".into(),
        new_password: "another password".into(),
    });
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::Online);
    assert!(vm.error.is_some() && vm.info.is_none() && !vm.changing_password);
    drop(server);
}

#[test]
fn a_changed_password_is_reported() {
    let mut h = Harness::new();
    let _server = h.online(0);
    h.dispatch(Event::ChangePassword {
        current_password: "correct horse".into(),
        new_password: "another password".into(),
    });
    let vm = h.view();
    assert!(vm.info.is_some() && vm.error.is_none());
}

#[test]
fn signing_out_also_ends_the_session_on_the_server() {
    let mut h = Harness::new();
    let _server = h.online(0);
    h.dispatch(Event::Logout);
    assert_eq!(h.view().connection, ConnectionState::LoggedOut);
    let requests = h.http.requests.lock().unwrap();
    let logout = requests
        .iter()
        .find(|r| r.url.ends_with("/api/logout"))
        .unwrap();
    assert_eq!(logout.bearer.as_deref(), Some("secret"));
}

fn open(h: &mut Harness, path: &str) {
    h.dispatch(Event::OpenAddress { path: path.into() });
}

fn settings_requests(h: &Harness) -> usize {
    let requests = h.http.requests.lock().unwrap();
    requests
        .iter()
        .filter(|r| r.url.ends_with("/api/admin/settings"))
        .count()
}

fn registration(h: &Harness) -> Option<RegistrationMode> {
    h.view().admin.and_then(|admin| admin.registration)
}

/// A signed-in core that restores its session and is still waiting to hear
/// from the server.
fn restoring_at(path: &str) -> Harness {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let mut h = Harness::with(config(), keychain);
    h.dispatch(Event::Init);
    open(&mut h, path);
    h
}

fn ready(is_admin: bool) -> ServerMsg {
    ServerMsg::Ready {
        user: me(),
        seq: 0,
        resumed: false,
        is_admin,
    }
}

#[test]
fn the_admin_page_does_not_exist_for_anyone_else() {
    let seen = |vm: ViewModel| (vm.not_found, vm.destination, vm.admin);

    // Signed out.
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    open(&mut h, "/nowhere");
    let nowhere = seen(h.view());
    assert!(nowhere.0);
    open(&mut h, "/admin");
    assert_eq!(seen(h.view()), nowhere);

    // Signed in without being the admin.
    let mut h = restoring_at("/nowhere");
    let server = h.accept();
    h.server_send(&server, ready(false));
    let nowhere = seen(h.view());
    assert!(nowhere.0);
    open(&mut h, "/admin/");
    assert_eq!(seen(h.view()), nowhere);
    h.dispatch(Event::SetRegistration {
        registration: RegistrationMode::Open,
    });
    assert_eq!(settings_requests(&h), 0);

    h.dispatch(Event::Navigate {
        to: Destination::Today,
    });
    assert!(!h.view().not_found);
    assert_eq!(h.view().address, "/");
}

#[test]
fn the_admin_changes_who_may_register() {
    let mut h = Harness::new();
    let _server = h.online(0);
    h.dispatch(Event::Navigate {
        to: Destination::Settings,
    });
    assert_eq!(settings_requests(&h), 0, "fetched only when shown");

    open(&mut h, "/admin");
    assert_eq!(h.view().destination, Destination::Admin);
    assert_eq!(h.view().address, "/admin");
    assert_eq!(registration(&h), Some(RegistrationMode::Invite));

    for mode in [RegistrationMode::Open, RegistrationMode::Invite] {
        h.dispatch(Event::SetRegistration { registration: mode });
        assert_eq!(h.http.settings.lock().unwrap().registration, mode);
        assert_eq!(registration(&h), Some(mode));
    }

    // Going back returns to the screen before; arriving again asks again.
    open(&mut h, "/");
    assert_eq!(h.view().destination, Destination::Settings);
    h.http.settings.lock().unwrap().registration = RegistrationMode::Open;
    open(&mut h, "/admin");
    assert_eq!(registration(&h), Some(RegistrationMode::Open));

    h.dispatch(Event::Logout);
    assert_eq!(h.view().admin, None);
    assert_eq!(h.view().destination, Destination::Today);
    assert!(!h.view().not_found);
}

#[test]
fn a_failed_change_shows_no_setting_until_the_server_says() {
    let mut h = Harness::new();
    let _server = h.online(0);
    open(&mut h, "/admin");
    *h.http.force_status.lock().unwrap() = Some(500);
    h.dispatch(Event::SetRegistration {
        registration: RegistrationMode::Open,
    });
    assert!(h.view().error.is_some());
    assert_eq!(
        h.view().admin,
        Some(AdminView {
            registration: None,
            loading: false,
            saving: false,
        })
    );

    *h.http.force_status.lock().unwrap() = None;
    h.advance(Duration::from_secs(10));
    assert_eq!(registration(&h), Some(RegistrationMode::Invite));
}

#[test]
fn a_restored_session_opens_the_admin_page_once_the_server_says_so() {
    let mut h = restoring_at("/admin");
    let vm = h.view();
    assert!(!vm.not_found && vm.admin.is_none());
    assert_ne!(vm.destination, Destination::Admin);

    let server = h.accept();
    h.server_send(&server, ready(true));
    assert_eq!(h.view().destination, Destination::Admin);
    assert_eq!(registration(&h), Some(RegistrationMode::Invite));
}

#[test]
fn an_expired_session_at_the_admin_address_finds_nothing() {
    let mut h = restoring_at("/admin");
    let server = h.accept();
    h.server_send(
        &server,
        ServerMsg::Error {
            code: ErrorCode::Unauthorized,
            nonce: None,
        },
    );
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::LoggedOut);
    assert!(vm.not_found);
}
