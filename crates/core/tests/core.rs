//! The core's behaviour against fake platform implementations.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_core::{
    Appearance, ConnectionState, DeliveryStatus, Destination, Event, HomeSection, InviteStep,
    JoinStep, Language, Observer, OnboardingStep, RegionSetting, RegistrationMode, SpacesView,
    ViewModel,
};
use common::*;
use platform::Method;
use platform::memory::MemoryStore;
use protocol::contact::{Contact, ContactFields};
use protocol::household::{Member, Role};
use protocol::profile::Profile;
use protocol::{ErrorCode, PROTOCOL_VERSION, Sequenced, User, UserId, Uuid};

fn bob() -> User {
    User {
        id: UserId(2),
        name: "bob".into(),
    }
}

fn texts(vm: &ViewModel) -> Vec<&str> {
    vm.messages.iter().map(|m| m.text.as_str()).collect()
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
    assert_eq!(h.keychain.peek("session_token").as_deref(), Some("secret"));
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::Online);
    assert_eq!(vm.me.as_ref().unwrap().name, "ada");
    assert_eq!(vm.selected_channel, Some(GENERAL));
    assert_eq!(vm.channels.len(), 2);
    assert_eq!(texts(&vm), ["earlier"]);
    assert!(!vm.loading);

    // The session check carries the token and the protocol version.
    let requests = h.http.requests.lock().unwrap();
    let check = requests
        .iter()
        .find(|r| r.url.contains("/api/session"))
        .unwrap();
    assert_eq!(check.bearer.as_deref(), Some("secret"));
    assert!(check.url.ends_with(&format!("?version={PROTOCOL_VERSION}")));
}

#[test]
fn init_restores_a_saved_session() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let mut h = Harness::with(config(), keychain);
    h.dispatch(Event::Init);
    assert_eq!(h.view().connection, ConnectionState::Online);
    let requests = h.http.requests.lock().unwrap();
    let check = requests
        .iter()
        .find(|r| r.url.contains("/api/session"))
        .unwrap();
    assert_eq!(check.bearer.as_deref(), Some("saved"));
}

#[test]
fn a_send_goes_from_sending_to_sequenced() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::SetDraft { text: "hi".into() });
    assert_eq!(h.view().draft, "hi");
    let revision = h.view().draft_revision;

    send(&mut h, "  hi  ");
    let vm = h.view();
    assert_eq!(vm.draft, "");
    assert!(vm.draft_revision > revision);
    assert_eq!(h.sent().len(), 1);
    assert_eq!(h.sent()[0].0, "hi");
    // The reply carries the message, so it is already in the log.
    assert_eq!(vm.messages.len(), 1);
    assert_eq!(vm.messages[0].seq, Some(1));
    assert!(vm.messages[0].mine);
    assert_eq!(vm.messages[0].status, DeliveryStatus::Sent);
}

#[test]
fn a_change_that_arrives_quickly_never_shows_as_not_sent() {
    let mut h = Harness::new();
    h.online();
    add(&mut h, "Pay rent");
    let sync = h.view().tasks.unwrap().sync;
    assert_eq!(sync.waiting, 0);
    assert!(!h.view().tasks.unwrap().home[0].waiting);
}

#[test]
fn a_queued_message_shows_as_sending_only_after_a_short_delay() {
    let mut h = Harness::new();
    h.online();
    h.server_down();
    send(&mut h, "slow");
    assert_ne!(h.view().messages[0].status, DeliveryStatus::Sending);
    h.advance(Duration::from_millis(400));
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Sending);
}

#[test]
fn a_message_sent_while_unreachable_goes_with_the_same_nonce_later() {
    let mut h = Harness::new();
    h.online();
    h.server_down();
    send(&mut h, "unconfirmed");
    h.advance(Duration::from_millis(400));
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Sending);
    assert_eq!(
        h.view().connection,
        ConnectionState::Reconnecting { attempt: 1 }
    );
    assert_eq!(h.session_checks(), 1, "waits before asking again");

    h.server_up();
    h.advance(Duration::from_secs(1));
    assert_eq!(h.view().connection, ConnectionState::Online);
    assert_eq!(
        h.sent().len(),
        1,
        "the failed attempt never reached the server"
    );
    let vm = h.view();
    assert_eq!(vm.messages.len(), 1);
    assert_eq!(vm.messages[0].status, DeliveryStatus::Sent);
}

#[test]
fn a_reply_lost_on_the_way_is_sent_again_without_duplicating() {
    let mut h = Harness::new();
    h.online();
    *h.http.lose_replies.lock().unwrap() = true;
    send(&mut h, "twice");
    assert_eq!(h.sent().len(), 1);
    *h.http.lose_replies.lock().unwrap() = false;
    h.advance(Duration::from_secs(1));
    let sent = h.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], sent[1], "same text and nonce");
    assert_eq!(texts(&h.view()), ["twice"]);
    assert_eq!(h.http.history.lock().unwrap().len(), 1, "stored once");
}

#[test]
fn backoff_grows_while_the_server_is_unreachable() {
    let mut h = Harness::new();
    h.online();
    h.server_down();
    // The next tick finds the server gone.
    h.advance(Duration::from_secs(10));
    assert_eq!(
        h.view().connection,
        ConnectionState::Reconnecting { attempt: 1 }
    );
    for attempt in 2..=4 {
        h.advance(Duration::from_secs(8));
        assert_eq!(
            h.view().connection,
            ConnectionState::Reconnecting { attempt }
        );
    }
    h.server_up();
    h.advance(Duration::from_secs(8));
    assert_eq!(h.view().connection, ConnectionState::Online);
}

#[test]
fn a_rejected_send_can_be_retried_or_discarded() {
    let mut h = Harness::new();
    h.online();
    *h.http.send_error.lock().unwrap() = Some((429, ErrorCode::RateLimited));
    send(&mut h, "spam");
    let (_, nonce) = h.sent().remove(0);
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Failed);
    assert!(h.view().error.is_some());

    h.dispatch(Event::RetryMessage { nonce });
    assert_eq!(h.sent().len(), 2);
    assert_eq!(h.sent()[1], ("spam".to_owned(), nonce));
    assert_eq!(h.view().messages[0].status, DeliveryStatus::Failed);

    h.dispatch(Event::DiscardMessage { nonce });
    assert!(h.view().messages.is_empty());
}

#[test]
fn messages_from_others_arrive_at_the_next_tick() {
    let mut h = Harness::new();
    h.online();
    assert!(h.view().messages.is_empty());
    h.message_arrives(1, GENERAL, "one");
    h.message_arrives(2, GENERAL, "two");
    assert_eq!(texts(&h.view()), ["one", "two"]);
}

#[test]
fn reconnecting_reloads_history() {
    let mut h = Harness::new();
    h.online();
    h.message_arrives(1, GENERAL, "stale");
    h.server_down();
    h.advance(Duration::from_secs(10));

    h.http.history.lock().unwrap().clear();
    h.http.history.lock().unwrap().push(Sequenced {
        seq: 90,
        msg: message(90, GENERAL, bob(), "fresh", Uuid::from_u128(90)),
    });
    h.server_up();
    h.advance(Duration::from_secs(1));
    assert_eq!(texts(&h.view()), ["fresh"]);
}

#[test]
fn version_mismatch_stops_reconnecting() {
    let mut h = Harness::new();
    *h.http.session_error.lock().unwrap() = Some((426, ErrorCode::VersionMismatch));
    h.online();
    assert_eq!(h.view().connection, ConnectionState::UpdateRequired);
    let checks = h.session_checks();

    h.advance(Duration::from_secs(120));
    h.dispatch(Event::Foreground);
    assert_eq!(h.session_checks(), checks);
    assert_eq!(h.view().connection, ConnectionState::UpdateRequired);
}

#[test]
fn an_expired_session_signs_out() {
    let mut h = Harness::new();
    h.online();
    *h.http.session_error.lock().unwrap() = Some((401, ErrorCode::Unauthorized));
    h.advance(Duration::from_secs(10));
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::LoggedOut);
    assert!(vm.channels.is_empty() && vm.me.is_none() && vm.error.is_some());
    assert_eq!(vm.last_email, "ada@example.org");
    assert_eq!(h.keychain.peek("session_token"), None);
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
fn background_stops_asking_and_foreground_checks_at_once() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::Background);
    assert_eq!(h.view().connection, ConnectionState::Offline);
    let checks = h.session_checks();
    h.advance(Duration::from_secs(120));
    assert_eq!(h.session_checks(), checks);

    h.dispatch(Event::Foreground);
    assert_eq!(h.session_checks(), checks + 1);
    assert_eq!(h.view().connection, ConnectionState::Online);
}

#[test]
fn foreground_checks_a_connection_that_looks_alive() {
    let mut h = Harness::new();
    h.online();
    let checks = h.session_checks();
    h.dispatch(Event::Foreground);
    assert_eq!(h.session_checks(), checks + 1);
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
    h.online();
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
fn drafts_are_per_channel() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::SetDraft {
        text: "for general".into(),
    });
    h.http.history.lock().unwrap().push(Sequenced {
        seq: 1,
        msg: message(1, RANDOM, bob(), "psst", Uuid::from_u128(1)),
    });

    h.dispatch(Event::SelectChannel { channel: RANDOM });
    let vm = h.view();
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

    h.online();
    let seen = recorder.0.lock().unwrap();
    assert!(seen.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(seen.last(), Some(&h.view()));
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
    h.online();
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

fn region(setting: RegionSetting, value: Option<&str>) -> Event {
    Event::SetRegion {
        setting,
        value: value.map(str::to_owned),
    }
}

/// An Austrian German device.
fn austrian(h: &mut Harness) {
    h.dispatch(device_languages(&["de-AT"]));
    h.dispatch(Event::SetDeviceRegion {
        locale: "de-AT".into(),
        utc_offset_minutes: 60,
    });
}

#[test]
fn region_settings_follow_the_device_until_one_is_chosen() {
    let mut h = Harness::new();
    austrian(&mut h);
    h.online();
    let shown = h.view().profile.unwrap().region;
    assert_eq!(shown.language.selected, "de");
    assert_eq!(shown.format.selected, "de-AT");
    assert_eq!(shown.currency.selected, "EUR");
    assert_eq!(shown.first_weekday.selected, "monday");
    assert!(shown.language.from_device && shown.currency.from_device);
    // Nothing is saved for the person.
    assert_eq!(*h.http.profile.lock().unwrap(), complete_profile());

    h.dispatch(region(RegionSetting::Language, Some("fr")));
    assert_eq!(h.view().language, Language::Fr);
    let saved = h.http.profile.lock().unwrap().clone();
    assert_eq!(saved.language.as_deref(), Some("fr"));
    assert_eq!(saved.currency, None);
    // The device changing does not undo a choice, but moves what follows it.
    h.dispatch(Event::SetDeviceRegion {
        locale: "en-US".into(),
        utc_offset_minutes: 0,
    });
    assert_eq!(h.view().language, Language::Fr);
    assert_eq!(h.view().profile.unwrap().region.currency.selected, "USD");

    h.dispatch(region(RegionSetting::Language, None));
    assert_eq!(h.view().language, Language::De);
    assert_eq!(h.http.profile.lock().unwrap().language, None);
}

#[test]
fn a_device_language_without_texts_shows_english() {
    let mut h = Harness::new();
    h.dispatch(device_languages(&["ja"]));
    assert_eq!(h.view().language, Language::En);
    h.dispatch(device_languages(&["pt-BR", "it-CH", "de"]));
    assert_eq!(h.view().language, Language::It);
}

#[test]
fn a_refused_region_choice_is_shown_as_before() {
    let mut h = Harness::new();
    h.online();
    *h.http.force_status.lock().unwrap() = Some(500);
    h.dispatch(region(RegionSetting::Language, Some("fr")));
    assert_eq!(h.view().language, Language::En);
    assert!(h.view().error.is_some());
}

#[test]
fn the_account_s_language_is_used_at_the_next_start_until_sign_out() {
    let mut first = Harness::new();
    first.online();
    first.dispatch(region(RegionSetting::Language, Some("es")));

    let mut second = Harness::with_stores(config(), MemoryStore::default(), first.store.clone());
    second.dispatch(device_languages(&["de"]));
    second.dispatch(Event::Init);
    assert_eq!(second.view().language, Language::Es);

    // The next person on this device gets the device's language.
    first.dispatch(Event::Logout);
    let mut third = Harness::with_stores(config(), MemoryStore::default(), first.store.clone());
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

    h.dispatch(device_languages(&["de"]));
    let german = h.view();
    assert_ne!(german.status, english.status);
    assert_ne!(german.error, english.error);
    // The detail is kept in every language.
    assert!(german.error.unwrap().contains("500"));
}

// ---- the wizard and the profile -------------------------------------------

fn save(handle: Option<&str>, first_name: Option<&str>, birthday: Option<&str>) -> Event {
    Event::SaveProfile {
        handle: handle.map(str::to_owned),
        first_name: first_name.map(str::to_owned),
        middle_name: None,
        surname: None,
        birthday: birthday.map(str::to_owned),
    }
}

fn step(h: &Harness) -> Option<OnboardingStep> {
    h.view().onboarding.map(|o| o.step)
}

fn profile_writes(h: &Harness) -> Vec<String> {
    let requests = h.http.requests.lock().unwrap();
    requests
        .iter()
        .filter(|r| r.url.contains("/api/profile") && r.method != Method::Get)
        .map(|r| r.json_body.clone().unwrap_or_default())
        .collect()
}

/// Signed in to an account with an empty profile.
fn newcomer() -> Harness {
    let mut h = Harness::new();
    *h.http.profile.lock().unwrap() = Profile::default();
    h.online();
    h
}

#[test]
fn the_wizard_needs_a_handle_and_a_first_name_and_skips_the_rest() {
    let mut h = newcomer();
    assert_eq!(step(&h), Some(OnboardingStep::Welcome));
    h.dispatch(Event::OnboardingNext);

    // Neither skipping nor moving on passes a required step.
    for required in [OnboardingStep::Handle, OnboardingStep::Name] {
        assert_eq!(step(&h), Some(required));
        h.dispatch(Event::OnboardingSkip);
        h.dispatch(Event::OnboardingNext);
        h.dispatch(save(None, None, None));
        assert_eq!(step(&h), Some(required));
        if required == OnboardingStep::Handle {
            h.dispatch(save(Some("a!"), None, None));
            assert!(h.view().profile.unwrap().errors.handle.is_some());
            assert!(profile_writes(&h).is_empty());
            h.dispatch(save(Some("Ada_L"), None, None));
        } else {
            h.dispatch(save(None, Some("  "), None));
            assert!(h.view().profile.unwrap().errors.first_name.is_some());
            h.dispatch(save(None, Some("Ada"), None));
        }
    }
    assert_eq!(h.view().me.unwrap().name, "ada_l");

    for optional in [
        OnboardingStep::Region,
        OnboardingStep::Picture,
        OnboardingStep::Birthday,
    ] {
        assert_eq!(step(&h), Some(optional));
        h.dispatch(Event::OnboardingSkip);
    }
    assert_eq!(step(&h), Some(OnboardingStep::Done));
    h.dispatch(Event::OnboardingNext);
    assert_eq!(step(&h), None);
    // A skipped step leaves its detail empty.
    let saved = h.http.profile.lock().unwrap().clone();
    assert_eq!(
        (saved.birthday, saved.picture, saved.language),
        (None, None, None)
    );
}

#[test]
fn a_taken_handle_stays_on_its_step() {
    let mut h = newcomer();
    h.dispatch(Event::OnboardingNext);
    *h.http.force_status.lock().unwrap() = Some(409);
    *h.http.force_body.lock().unwrap() = r#"{"code":"handle_taken","message":"taken"}"#.into();
    h.dispatch(save(Some("ada"), None, None));
    assert_eq!(step(&h), Some(OnboardingStep::Handle));
    let profile = h.view().profile.unwrap();
    assert!(profile.errors.handle.is_some() && !profile.saving);
}

#[test]
fn a_birthday_after_the_device_s_today_is_refused() {
    // The fake clock starts at midnight UTC on 1 January 1970.
    let mut h = Harness::new();
    h.online();
    h.dispatch(save(None, None, Some("1970-01-02")));
    assert!(h.view().profile.unwrap().errors.birthday.is_some());
    assert!(profile_writes(&h).is_empty());

    // A day further east it has already begun.
    h.dispatch(Event::SetDeviceRegion {
        locale: "en".into(),
        utc_offset_minutes: 24 * 60,
    });
    h.dispatch(save(None, None, Some("1970-01-02")));
    assert_eq!(h.view().profile.unwrap().birthday, "1970-01-02");
}

#[test]
fn saving_the_profile_sends_only_what_changed() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::SaveProfile {
        handle: Some("ada".into()),
        first_name: Some("Ada".into()),
        middle_name: Some(String::new()),
        surname: Some("Lovelace".into()),
        birthday: Some(String::new()),
    });
    assert_eq!(profile_writes(&h), [r#"{"surname":"Lovelace"}"#]);
    assert!(h.view().info.is_some());
    assert_eq!(h.view().profile.unwrap().initials, "AL");
}

#[test]
fn a_picture_is_checked_before_it_is_sent_and_kept_after() {
    let mut h = Harness::new();
    h.online();
    // "text" is no picture.
    h.dispatch(Event::UploadPicture {
        data: "dGV4dA==".into(),
    });
    assert!(h.view().profile.unwrap().errors.picture.is_some());
    assert!(profile_writes(&h).is_empty() && h.app.picture().is_none());

    // The first bytes of a PNG file.
    h.dispatch(Event::UploadPicture {
        data: "iVBORw0KGgo=".into(),
    });
    let profile = h.view().profile.unwrap();
    assert!(profile.has_picture && profile.errors.picture.is_none());
    assert_ne!(profile.picture_revision, 0);
    assert!(h.app.picture().is_some());

    h.dispatch(Event::RemovePicture);
    let profile = h.view().profile.unwrap();
    assert!(!profile.has_picture && profile.picture_revision == 0);
    assert!(h.app.picture().is_none());
}

#[test]
fn json_shape_matches_the_web_types() {
    let mut h = Harness::new();
    h.online();
    h.message_arrives(1, GENERAL, "x");
    let vm = serde_json::to_value(h.view()).unwrap();
    // The option lists are long; their shape is what matters.
    let profile = vm["profile"].clone();
    assert_eq!(
        profile["region"]["language"]["options"][0],
        serde_json::json!({"value": "en", "label": "English"})
    );
    assert_eq!(profile["errors"]["handle"], serde_json::Value::Null);
    assert_eq!(profile["picture_revision"], 0);
    let admin_invites = vm["admin"]["invites"].clone();
    assert_eq!(
        admin_invites,
        serde_json::json!({
            "list": null,
            "loading": false,
            "creating": false,
            "cancelling": null,
            "new_link": null,
            "validity": [
                {"days": 1, "label": "1 day", "is_default": false},
                {"days": 7, "label": "7 days", "is_default": true},
                {"days": 30, "label": "30 days", "is_default": false},
            ],
        })
    );
    // The month grid is long too; its keys are what the shells read.
    let calendar = vm["calendar"].clone();
    let mut keys: Vec<&str> = calendar
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "cells",
            "colors",
            "default_space",
            "month",
            "month_title",
            "on_today",
            "selected",
            "spaces",
            "sync",
            "today",
            "tomorrow",
            "weekdays"
        ]
    );
    let cell = calendar["cells"][0].as_object().unwrap();
    assert!(
        [
            "day", "number", "in_month", "today", "selected", "markers", "more", "label"
        ]
        .iter()
        .all(|key| cell.contains_key(*key))
    );
    assert_eq!(
        vm,
        serde_json::json!({
            "calendar": calendar,
            "connection": {"kind": "online"},
            "destination": "today",
            "home_section": null,
            "home_overview": vm["home_overview"].clone(),
            "settings_menu": ["profile", "appearance", "household", "admin", "about"],
            "not_found": false,
            "address": "/",
            "admin": {
                "registration": null,
                "loading": false,
                "saving": false,
                "invites": admin_invites,
            },
            "invite": null,
            "spaces": {
                "spaces": [{
                    "id": null,
                    "name": "Personal",
                    "selected": true,
                    "avatars": [{"initials": "AD", "tone": 1}],
                    "more": 0,
                }],
                "current": "Personal",
                "loading": false,
                "creating": false,
                "name_error": null,
                "form_revision": 0,
                "notice": null,
                "household": null,
            },
            "join": null,
            "appearance": "system",
            "language": "en",
            "format_locale": "en-US",
            "awaiting_profile": false,
            "onboarding": null,
            "profile": profile,
            "status": "Online",
            "notes": {
                "rows": [],
                "search": "",
                "searching": false,
            },
            "tasks": {
                "home": [],
                "today": [],
                "routines": [],
                "routines_today": [],
                "routine_filter": null,
                "assignees": [],
                "sync": {"offline": false, "waiting": 0, "text": ""},
            },
            "contacts": {
                "rows": [],
                "total": 0,
                "saved": 0,
                "sync": {"offline": false, "waiting": 0, "text": ""},
            },
            "contact_query": "",
            "inventory": {
                "rows": [],
                "total": 0,
                "saved": 0,
                "sync": {"offline": false, "waiting": 0, "text": ""},
            },
            "item_query": "",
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
            "password_info": null,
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
    let event: Event = serde_json::from_str(r#"{"type":"create_invite","valid_days":7}"#).unwrap();
    assert_eq!(event, Event::CreateInvite { valid_days: 7 });
    let event: Event = serde_json::from_str(r#"{"type":"dismiss_invite_link"}"#).unwrap();
    assert_eq!(event, Event::DismissInviteLink);
    let event: Event =
        serde_json::from_str(r#"{"type":"set_region","setting":"first_weekday","value":null}"#)
            .unwrap();
    assert_eq!(event, region(RegionSetting::FirstWeekday, None));
    let event: Event = serde_json::from_str(r#"{"type":"save_profile","handle":"ada"}"#).unwrap();
    assert_eq!(event, save(Some("ada"), None, None));
}

#[test]
fn a_wrong_current_password_keeps_the_session() {
    let mut h = Harness::new();
    h.online();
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
}

#[test]
fn a_changed_password_is_reported() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::ChangePassword {
        current_password: "correct horse".into(),
        new_password: "another password".into(),
    });
    let vm = h.view();
    // The news belongs under the password form, not under the profile's.
    assert!(vm.password_info.is_some() && vm.info.is_none() && vm.error.is_none());
}

#[test]
fn signing_out_also_ends_the_session_on_the_server() {
    let mut h = Harness::new();
    h.online();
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
    *h.http.hold_session.lock().unwrap() = true;
    h.dispatch(Event::Init);
    open(&mut h, path);
    h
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
    *h.http.session_admin.lock().unwrap() = false;
    h.release_session();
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
    h.online();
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
    h.online();
    open(&mut h, "/admin");
    *h.http.force_status.lock().unwrap() = Some(500);
    h.dispatch(Event::SetRegistration {
        registration: RegistrationMode::Open,
    });
    assert!(h.view().error.is_some());
    let admin = h.view().admin.unwrap();
    assert!(admin.registration.is_none() && !admin.loading && !admin.saving);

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

    h.release_session();
    assert_eq!(h.view().destination, Destination::Admin);
    assert_eq!(registration(&h), Some(RegistrationMode::Invite));
}

#[test]
fn an_expired_session_at_the_admin_address_finds_nothing() {
    let mut h = restoring_at("/admin");
    *h.http.session_error.lock().unwrap() = Some((401, ErrorCode::Unauthorized));
    h.release_session();
    let vm = h.view();
    assert_eq!(vm.connection, ConnectionState::LoggedOut);
    assert!(vm.not_found);
}

fn invite_step(h: &Harness) -> Option<InviteStep> {
    h.view().invite.map(|invite| invite.step)
}

/// The bodies sent to `path`, oldest first.
fn sent_to(h: &Harness, path: &str) -> Vec<String> {
    let requests = h.http.requests.lock().unwrap();
    requests
        .iter()
        .filter(|r| r.url.ends_with(path))
        .filter_map(|r| r.json_body.clone())
        .collect()
}

fn register() -> Event {
    Event::Register {
        email: "bob@example.org".into(),
        password: "correct horse".into(),
    }
}

#[test]
fn an_invite_link_offers_registration_and_is_sent_with_it() {
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    open(&mut h, "/invite#secret-token");
    let vm = h.view();
    assert_eq!(invite_step(&h), Some(InviteStep::Register));
    assert!(!vm.not_found);
    assert_eq!(vm.address, "/invite", "the token is not repeated");
    assert_eq!(sent_to(&h, "/api/invite"), [r#"{"token":"secret-token"}"#]);

    h.dispatch(register());
    assert!(sent_to(&h, "/api/register")[0].contains(r#""invite":"secret-token""#));
    let vm = h.view();
    assert!(vm.invite.is_none());
    assert_eq!(vm.address, "/");
}

#[test]
fn leaving_an_invite_link_forgets_it() {
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    open(&mut h, "/invite#secret-token");
    h.dispatch(Event::Navigate {
        to: Destination::Today,
    });
    assert!(h.view().invite.is_none());
    h.dispatch(register());
    assert!(!sent_to(&h, "/api/register")[0].contains("invite"));
}

#[test]
fn a_link_that_does_not_work_says_why() {
    let refuse = |h: &mut Harness, code: &str| {
        *h.http.force_status.lock().unwrap() = Some(410);
        *h.http.force_body.lock().unwrap() = format!(r#"{{"code":"{code}","message":""}}"#);
    };
    let mut notes = Vec::new();
    for code in [
        "invite_unknown",
        "invite_used",
        "invite_expired",
        "invite_cancelled",
    ] {
        let mut h = Harness::new();
        h.dispatch(Event::Init);
        refuse(&mut h, code);
        open(&mut h, "/invite#secret-token");
        assert_eq!(invite_step(&h), Some(InviteStep::Refused));
        let note = h.view().invite.unwrap().note;
        assert!(!notes.contains(&note), "each reason reads differently");
        notes.push(note);
    }

    // It may stop working between opening it and registering.
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    open(&mut h, "/invite#secret-token");
    refuse(&mut h, "invite_used");
    h.dispatch(register());
    assert_eq!(invite_step(&h), Some(InviteStep::Refused));
    assert_eq!(h.view().connection, ConnectionState::LoggedOut);

    // Without an answer the form shows, and the server decides later.
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    *h.http.force_status.lock().unwrap() = Some(500);
    open(&mut h, "/invite#secret-token");
    assert_eq!(invite_step(&h), Some(InviteStep::Register));
    assert!(h.view().error.is_some());
}

#[test]
fn a_signed_in_person_must_sign_out_to_use_a_link() {
    let mut h = restoring_at("/invite#secret-token");
    assert_eq!(invite_step(&h), Some(InviteStep::SignedIn));
    assert!(sent_to(&h, "/api/invite").is_empty());
    h.dispatch(Event::Logout);
    assert_eq!(invite_step(&h), Some(InviteStep::Register));
    assert_eq!(sent_to(&h, "/api/invite").len(), 1);
}

#[test]
fn the_admin_creates_and_cancels_invites() {
    let mut h = Harness::new();
    h.online();
    let invites = |h: &Harness| h.view().admin.unwrap().invites;
    open(&mut h, "/admin");
    assert_eq!(invites(&h).list, Some(Vec::new()));

    h.dispatch(Event::CreateInvite { valid_days: 1 });
    let shown = invites(&h);
    assert_eq!(shown.new_link.as_deref(), Some("/invite#fresh"));
    let rows = shown.list.unwrap();
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].created, rows[0].expires);

    // The link is gone once the page was left; the invite stays.
    open(&mut h, "/");
    open(&mut h, "/admin");
    assert!(invites(&h).new_link.is_none());
    assert_eq!(invites(&h).list.unwrap().len(), 1);

    h.dispatch(Event::CancelInvite { id: rows[0].id });
    let shown = invites(&h);
    assert_eq!(shown.list, Some(Vec::new()));
    assert!(shown.cancelling.is_none());
}

fn join_step(h: &Harness) -> Option<JoinStep> {
    h.view().join.map(|join| join.step)
}

fn spaces(h: &Harness) -> SpacesView {
    h.view().spaces.expect("signed in")
}

fn member(id: u64, name: &str, role: Role) -> Member {
    Member {
        id: UserId(id),
        name: name.into(),
        role,
    }
}

/// Signed in and in the household "Maple Street", whose screen is open.
fn at_home(role: Role, members: Vec<Member>) -> Harness {
    let mut h = Harness::new();
    h.http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", role));
    *h.http.members.lock().unwrap() = members;
    h.online();
    h.dispatch(Event::SelectSpace { household: Some(7) });
    h.dispatch(Event::Navigate {
        to: Destination::Household,
    });
    h
}

fn requests_to(h: &Harness, method: Method, path: &str) -> usize {
    let requests = h.http.requests.lock().unwrap();
    requests
        .iter()
        .filter(|r| r.method == method && r.url.ends_with(path))
        .count()
}

#[test]
fn a_household_link_waits_through_signing_in_and_a_restart() {
    let mut h = Harness::new();
    h.dispatch(Event::Init);
    open(&mut h, "/join#secret");
    let vm = h.view();
    assert_eq!(join_step(&h), Some(JoinStep::SignIn));
    assert_eq!(vm.address, "/join", "the token is not repeated");
    let join = vm.join.unwrap();
    // A link for the mobile apps leads to the same invite.
    let app_link = join.app_link.unwrap();
    let mut phone = Harness::new();
    phone.dispatch(Event::OpenInviteLink { link: app_link });
    assert_eq!(join_step(&phone), Some(JoinStep::SignIn));
    assert!(join.title.contains("Maple Street") && join.title.contains("@bo"));

    // The app is closed before an account exists.
    let mut again = Harness::with(config(), h.keychain.clone());
    again.dispatch(Event::Init);
    assert_eq!(join_step(&again), Some(JoinStep::SignIn));
    again.online();
    assert_eq!(join_step(&again), Some(JoinStep::Offer));
    assert!(
        sent_to(&again, "/api/register").is_empty(),
        "a household link creates no account"
    );

    again.dispatch(Event::AcceptInvite);
    assert_eq!(join_step(&again), None);
    let spaces = spaces(&again);
    assert_eq!(spaces.current, "Maple Street");
    assert!(spaces.notice.is_some());
    assert_eq!(again.view().destination, Destination::Household);

    // Answered, so a restart does not ask again.
    let mut later = Harness::with(config(), again.keychain.clone());
    later.dispatch(Event::Init);
    assert_eq!(join_step(&later), None);
}

#[test]
fn a_declined_or_signed_out_link_is_forgotten() {
    for answer in [Event::DismissInvite, Event::Logout] {
        let mut h = Harness::new();
        h.online();
        h.dispatch(Event::OpenInviteLink {
            link: "https://home.example/join#secret".into(),
        });
        assert_eq!(join_step(&h), Some(JoinStep::Offer));
        h.dispatch(answer);
        assert_eq!(join_step(&h), None);
        assert_eq!(requests_to(&h, Method::Post, "/accept"), 0);
        let mut again = Harness::with(config(), h.keychain.clone());
        again.dispatch(Event::Init);
        assert_eq!(join_step(&again), None);
    }
}

#[test]
fn a_household_link_that_does_not_work_cannot_be_accepted() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::OpenInviteLink {
        link: "https://home.example/invite#secret".into(),
    });
    assert!(h.view().error.is_some(), "a server invite is another thing");
    assert_eq!(join_step(&h), None);

    *h.http.force_status.lock().unwrap() = Some(410);
    *h.http.force_body.lock().unwrap() = r#"{"code":"invite_expired","message":""}"#.into();
    open(&mut h, "/join#secret");
    assert_eq!(join_step(&h), Some(JoinStep::Refused));
    h.dispatch(Event::AcceptInvite);
    assert_eq!(requests_to(&h, Method::Post, "/accept"), 0);
}

#[test]
fn a_removed_member_falls_back_to_the_personal_space() {
    let mut h = at_home(
        Role::Member,
        vec![
            member(2, "bob", Role::Owner),
            member(1, "ada", Role::Member),
        ],
    );
    assert!(spaces(&h).household.is_some());

    // The space is remembered on the device.
    let mut again = Harness::with_stores(config(), h.keychain.clone(), h.store.clone());
    again
        .http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", Role::Member));
    again.dispatch(Event::Init);
    *again.http.session_admin.lock().unwrap() = false;
    again.release_session();
    assert_eq!(spaces(&again).current, "Maple Street");

    // Somebody else removes them; the next check notices.
    h.http.households.lock().unwrap().clear();
    h.advance(Duration::from_secs(10));
    let shown = spaces(&h);
    assert!(shown.household.is_none());
    assert_eq!(shown.current, "Personal");
    assert!(shown.notice.unwrap().contains("Maple Street"));
}

#[test]
fn members_may_leave_but_only_owners_remove_and_invite() {
    let mut h = at_home(
        Role::Member,
        vec![
            member(2, "bob", Role::Owner),
            member(1, "ada", Role::Member),
        ],
    );
    let shown = spaces(&h).household.unwrap();
    assert!(shown.invites.is_none() && shown.can_leave);
    assert!(shown.members.unwrap().iter().all(|m| !m.can_remove));
    h.dispatch(Event::RemoveMember { user: UserId(2) });
    h.dispatch(Event::CreateHouseholdInvite { valid_days: 7 });
    assert!(spaces(&h).household.unwrap().confirm.is_none());
    assert_eq!(requests_to(&h, Method::Post, "/invites"), 0);

    // Leaving asks first.
    h.dispatch(Event::LeaveHousehold);
    assert!(spaces(&h).household.unwrap().confirm.is_some());
    assert_eq!(requests_to(&h, Method::Delete, "/members/1"), 0);
    h.dispatch(Event::ConfirmHousehold);
    assert_eq!(requests_to(&h, Method::Delete, "/members/1"), 1);
    let shown = spaces(&h);
    assert_eq!(shown.current, "Personal");
    assert!(shown.notice.is_none(), "leaving oneself is no news");
}

#[test]
fn an_owner_removes_members_and_shares_links() {
    let mut h = at_home(
        Role::Owner,
        vec![
            member(1, "ada", Role::Owner),
            member(2, "bob", Role::Member),
        ],
    );
    let shown = spaces(&h).household.unwrap();
    assert!(!shown.can_leave, "others would be left without an owner");
    assert!(shown.leave_note.is_some());

    h.dispatch(Event::CreateHouseholdInvite { valid_days: 1 });
    let shown = spaces(&h).household.unwrap();
    assert_eq!(shown.share_link.as_deref(), Some("http://test/join#fresh"));
    assert_eq!(
        shown.invites.unwrap().new_link.as_deref(),
        Some("/join#fresh")
    );

    h.dispatch(Event::RemoveMember { user: UserId(2) });
    h.dispatch(Event::ConfirmHousehold);
    let shown = spaces(&h).household.unwrap();
    assert_eq!(shown.members.unwrap().len(), 1);
    assert!(shown.can_leave);
}

#[test]
fn a_new_household_needs_a_name_and_becomes_the_current_space() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::CreateHousehold { name: "  ".into() });
    assert!(spaces(&h).name_error.is_some());
    assert_eq!(requests_to(&h, Method::Post, "/api/households"), 0);
    let before = spaces(&h).form_revision;

    for name in [" Maple Street ", "Garden"] {
        h.dispatch(Event::CreateHousehold { name: name.into() });
    }
    let shown = spaces(&h);
    assert!(shown.name_error.is_none() && shown.form_revision > before);
    assert_eq!(shown.current, "Garden");
    assert_eq!(shown.spaces.len(), 3, "the personal space and both");
}

#[test]
fn nobody_else_asks_for_invites() {
    let mut h = restoring_at("/admin");
    *h.http.session_admin.lock().unwrap() = false;
    h.release_session();
    h.dispatch(Event::CreateInvite { valid_days: 7 });
    h.dispatch(Event::CancelInvite { id: 1 });
    let requests = h.http.requests.lock().unwrap();
    assert!(
        !requests
            .iter()
            .any(|r| r.url.contains("/api/admin/invites"))
    );
}

// ---- tasks ------------------------------------------------------------------

use protocol::task::{Task, TaskSpace};

fn add(h: &mut Harness, title: &str) {
    h.dispatch(Event::AddTask {
        title: title.into(),
        note: None,
        due: None,
        assignee: None,
    });
}

fn titles(rows: &[app_core::TaskRow]) -> Vec<&str> {
    rows.iter().map(|row| row.title.as_str()).collect()
}

fn task(id: u64, title: &str, due: Option<&str>, version: u64) -> Task {
    Task {
        id,
        space: TaskSpace::Personal,
        title: title.into(),
        note: None,
        due: due.map(str::to_owned),
        assignee: None,
        done: false,
        repeat: None,
        deleted: false,
        version,
    }
}

#[test]
fn tasks_made_and_ticked_offline_survive_a_restart_and_reach_the_server() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let store = MemoryStore::default();
    let mut h = Harness::with_stores(config(), keychain.clone(), store.clone());
    // Seen online once, so the device knows whose data it holds.
    h.dispatch(Event::Init);
    h.server_down();
    add(&mut h, "  Buy milk ");
    h.advance(Duration::from_millis(400));
    let tasks = h.view().tasks.unwrap();
    assert_eq!(titles(&tasks.home), ["Buy milk"]);
    assert!(tasks.sync.offline && tasks.sync.waiting == 1 && tasks.home[0].waiting);
    h.dispatch(Event::SetTaskDone {
        id: tasks.home[0].id.clone(),
        done: true,
    });
    let tasks = h.view().tasks.unwrap();
    assert!(tasks.home[0].done && tasks.sync.waiting == 2);
    drop(h);

    // The app starts again, still without a network: the task is there.
    let mut h = Harness::with_stores(config(), keychain, store);
    *h.http.unreachable.lock().unwrap() = true;
    h.dispatch(Event::Init);
    h.advance(Duration::from_millis(400));
    let tasks = h.view().tasks.unwrap();
    assert!(tasks.home[0].done && tasks.sync.waiting == 2);

    // Back online: both changes go to the server in order, as one task.
    *h.http.unreachable.lock().unwrap() = false;
    for _ in 0..6 {
        h.advance(Duration::from_secs(10));
    }
    let stored = h.http.tasks.lock().unwrap().list.clone();
    assert_eq!(stored.len(), 1);
    assert!(stored[0].done && stored[0].title == "Buy milk");
    let tasks = h.view().tasks.unwrap();
    assert_eq!(tasks.sync.waiting, 0);
    assert!(tasks.home.iter().all(|row| !row.waiting));
    assert_eq!(tasks.home.len(), 1, "one row, not a local and a server one");
}

#[test]
fn a_lost_reply_followed_by_a_retry_leaves_one_task() {
    let mut h = Harness::new();
    h.online();
    *h.http.lose_replies.lock().unwrap() = true;
    add(&mut h, "Pay rent");
    assert_eq!(h.http.tasks.lock().unwrap().list.len(), 1, "it arrived");
    h.advance(Duration::from_millis(400));
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 1, "but nobody knows");
    *h.http.lose_replies.lock().unwrap() = false;
    h.advance(Duration::from_secs(10));
    assert_eq!(h.http.tasks.lock().unwrap().list.len(), 1);
    let tasks = h.view().tasks.unwrap();
    assert_eq!((tasks.sync.waiting, tasks.home.len()), (0, 1));
}

#[test]
fn a_change_the_server_refuses_for_good_is_dropped_and_reported() {
    let mut h = Harness::new();
    h.http
        .tasks
        .lock()
        .unwrap()
        .put("Old", TaskSpace::Personal, None);
    h.online();
    h.settle();
    let row = h.view().tasks.unwrap().home[0].clone();
    // Someone else's change removed it from the server's side.
    h.http.tasks.lock().unwrap().list.clear();
    h.dispatch(Event::SetTaskDone {
        id: row.id,
        done: true,
    });
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
    assert!(h.view().error.is_some());
}

#[test]
fn a_change_made_elsewhere_arrives_at_the_next_tick_and_after_reconnecting() {
    let mut h = Harness::new();
    h.online();
    h.server_has_task(task(5, "Live", None, 3));
    assert_eq!(titles(&h.view().tasks.unwrap().home), ["Live"]);

    // While disconnected a task is added on another device.
    h.server_down();
    h.tick();
    h.http
        .tasks
        .lock()
        .unwrap()
        .put("Missed", TaskSpace::Personal, None);
    h.server_up();
    h.advance(Duration::from_secs(2));
    assert!(titles(&h.view().tasks.unwrap().home).contains(&"Missed"));
}

#[test]
fn open_tasks_come_first_by_due_day_and_overdue_ones_are_marked() {
    let mut h = Harness::new();
    h.online();
    // The fake clock stands at 1 January 1970.
    for (id, title, due, done) in [
        (1, "no day", None, false),
        (2, "tomorrow", Some("1970-01-02"), false),
        (3, "late", Some("1969-12-30"), false),
        (4, "today", Some("1970-01-01"), false),
        (5, "finished", Some("1969-12-01"), true),
    ] {
        let task = Task {
            done,
            ..task(id, title, due, id)
        };
        h.server_has_task(task);
    }
    let tasks = h.view().tasks.unwrap();
    assert_eq!(
        titles(&tasks.home),
        ["late", "today", "tomorrow", "no day", "finished"]
    );
    let overdue: Vec<bool> = tasks.home.iter().map(|r| r.overdue).collect();
    assert_eq!(
        overdue,
        [true, false, false, false, false],
        "done is not overdue"
    );
    // Today has what is due today or earlier, and not what is done.
    assert_eq!(titles(&tasks.today), ["late", "today"]);
}

#[test]
fn ticking_a_task_on_today_changes_it_everywhere() {
    let mut h = Harness::new();
    h.online();
    let late = h
        .http
        .tasks
        .lock()
        .unwrap()
        .put("late", TaskSpace::Personal, Some("1969-12-30"));
    h.server_has_task(late);
    let id = h.view().tasks.unwrap().today[0].id.clone();
    h.dispatch(Event::SetTaskDone { id, done: true });
    let tasks = h.view().tasks.unwrap();
    assert!(tasks.today.is_empty() && tasks.home[0].done);
    assert!(h.http.tasks.lock().unwrap().list[0].done);
    assert_eq!(tasks.sync.waiting, 0);
}

#[test]
fn only_household_members_can_be_given_a_task() {
    let mut h = Harness::new();
    h.http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", Role::Member));
    h.online();
    let assign = |h: &mut Harness, who: u64| {
        h.dispatch(Event::AddTask {
            title: "Cook".into(),
            note: None,
            due: None,
            assignee: Some(UserId(who)),
        });
    };
    // Personal tasks have no assignee.
    assign(&mut h, 2);
    assert!(h.view().error.is_some());
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);

    h.dispatch(Event::SelectSpace { household: Some(7) });
    assert_eq!(h.view().tasks.unwrap().assignees.len(), 2);
    assign(&mut h, 9);
    assert!(h.view().error.is_some());
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
    assign(&mut h, 2);
    let tasks = h.view().tasks.unwrap();
    assert_eq!(tasks.home[0].assignee.as_deref(), Some("@bo"));
    assert_eq!(
        h.http.tasks.lock().unwrap().list[0].assignee,
        Some(UserId(2))
    );
}

#[test]
fn bad_input_makes_no_task() {
    let mut h = Harness::new();
    h.online();
    for (title, due) in [
        ("", None),
        ("   ", None),
        ("x", Some("soon")),
        ("x", Some("2026-02-30")),
    ] {
        h.dispatch(Event::AddTask {
            title: title.into(),
            note: None,
            due: due.map(str::to_owned),
            assignee: None,
        });
        assert!(h.view().error.is_some(), "{title:?} {due:?}");
        assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
        h.dispatch(Event::DismissError);
    }
}

fn add_contact(h: &mut Harness, name: &str, phone: Option<&str>, email: Option<&str>) {
    h.dispatch(Event::AddContact {
        name: name.into(),
        role: None,
        phone: phone.map(str::to_owned),
        email: email.map(str::to_owned),
        note: None,
    });
}

fn names(rows: &[app_core::ContactRow]) -> Vec<&str> {
    rows.iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn contacts_made_edited_and_deleted_offline_survive_a_restart_and_reach_the_server() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let store = MemoryStore::default();
    let mut h = Harness::with_stores(config(), keychain.clone(), store.clone());
    // Seen online once, so the device knows whose data it holds.
    h.dispatch(Event::Init);
    h.server_down();
    add_contact(&mut h, " Dr. Weiss ", Some("+49 30 1234"), None);
    add_contact(&mut h, "Plumber", None, Some("pipes@example.org"));
    add_contact(&mut h, "Old school", None, None);
    h.advance(Duration::from_millis(400));
    let contacts = h.view().contacts.unwrap();
    assert_eq!(
        names(&contacts.rows),
        ["Dr. Weiss", "Old school", "Plumber"]
    );
    assert!(contacts.sync.offline && contacts.sync.waiting == 3);
    let doctor = contacts.rows[0].clone();
    h.dispatch(Event::EditContact {
        id: doctor.id,
        name: "Dr. Weiss".into(),
        role: Some("Dentist".into()),
        phone: Some("+49 30 1234".into()),
        email: None,
        note: None,
    });
    h.dispatch(Event::DeleteContact {
        id: contacts.rows[1].id.clone(),
    });
    drop(h);

    // The app starts again, still without a network: the changes are there.
    let mut h = Harness::with_stores(config(), keychain, store);
    *h.http.unreachable.lock().unwrap() = true;
    h.dispatch(Event::Init);
    h.advance(Duration::from_millis(400));
    let contacts = h.view().contacts.unwrap();
    assert_eq!(names(&contacts.rows), ["Dr. Weiss", "Plumber"]);
    assert_eq!(contacts.rows[0].role.as_deref(), Some("Dentist"));
    assert_eq!(contacts.sync.waiting, 5);

    // Back online: everything reaches the server, once.
    *h.http.unreachable.lock().unwrap() = false;
    for _ in 0..6 {
        h.advance(Duration::from_secs(10));
    }
    let stored = h.http.contacts.lock().unwrap().list.clone();
    assert_eq!(stored.len(), 3);
    assert_eq!(stored.iter().filter(|c| c.deleted).count(), 1);
    let contacts = h.view().contacts.unwrap();
    assert_eq!(contacts.sync.waiting, 0);
    assert_eq!(names(&contacts.rows), ["Dr. Weiss", "Plumber"]);
    assert!(contacts.rows.iter().all(|row| !row.waiting));
}

#[test]
fn calling_and_writing_are_offered_only_for_filled_fields() {
    let mut h = Harness::new();
    h.online();
    add_contact(
        &mut h,
        "Both",
        Some("+49 (30) 12-34"),
        Some("a@example.org"),
    );
    add_contact(&mut h, "Phone only", Some("0301234"), None);
    add_contact(&mut h, "Nothing", None, None);
    let rows = h.view().contacts.unwrap().rows;
    let by_name = |name: &str| rows.iter().find(|r| r.name == name).unwrap().clone();
    let both = by_name("Both");
    assert_eq!(
        both.call_link.as_deref(),
        Some("tel:+493012-34".replace('-', "").as_str())
    );
    assert_eq!(both.email_link.as_deref(), Some("mailto:a@example.org"));
    assert!(by_name("Phone only").email_link.is_none());
    let nothing = by_name("Nothing");
    assert!(nothing.call_link.is_none() && nothing.email_link.is_none());
    assert!(both.call_label.starts_with("Call") && both.call_label.contains("Both"));
}

#[test]
fn an_invalid_email_is_refused_with_a_message_and_nothing_is_queued() {
    let mut h = Harness::new();
    h.online();
    for email in [
        "nope",
        "a@b",
        "a b@example.org",
        "@example.org",
        "a@@example.org",
    ] {
        add_contact(&mut h, "Ann", None, Some(email));
        assert!(h.view().error.is_some(), "{email:?}");
        assert_eq!(h.view().contacts.unwrap().sync.waiting, 0, "{email:?}");
        h.dispatch(Event::DismissError);
    }
    // The same goes for the other fields, and editing a contact.
    add_contact(&mut h, "  ", None, None);
    assert!(h.view().error.is_some());
    h.dispatch(Event::DismissError);
    add_contact(&mut h, "Ann", Some("call me"), None);
    assert!(h.view().error.is_some());
    h.dispatch(Event::DismissError);
    add_contact(&mut h, "Ann", None, Some("ann@example.org"));
    assert!(h.view().error.is_none());
    let row = h.view().contacts.unwrap().rows[0].clone();
    h.dispatch(Event::EditContact {
        id: row.id,
        name: "Ann".into(),
        role: None,
        phone: None,
        email: Some("broken".into()),
        note: None,
    });
    assert!(h.view().error.is_some());
    assert_eq!(
        h.view().contacts.unwrap().rows[0].email.as_deref(),
        Some("ann@example.org")
    );
}

#[test]
fn the_saved_counter_tells_a_form_that_it_was_accepted() {
    let mut h = Harness::new();
    h.online();
    let before = h.view().contacts.unwrap().saved;
    add_contact(&mut h, "Ann", None, Some("nope"));
    assert_eq!(h.view().contacts.unwrap().saved, before);
    add_contact(&mut h, "Ann", None, None);
    assert_ne!(h.view().contacts.unwrap().saved, before);
}

#[test]
fn search_looks_in_every_field_and_keeps_the_total() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::AddContact {
        name: "Dr. Weiss".into(),
        role: Some("Dentist".into()),
        phone: Some("+49 30 1234".into()),
        email: Some("weiss@praxis.example".into()),
        note: Some("Closed on Fridays".into()),
    });
    add_contact(&mut h, "Plumber", None, None);
    let search = |h: &mut Harness, query: &str| {
        h.dispatch(Event::SetContactSearch {
            query: query.into(),
        });
        let view = h.view();
        let contacts = view.contacts.unwrap();
        (names(&contacts.rows).join(","), contacts.total)
    };
    assert_eq!(search(&mut h, "dentist"), ("Dr. Weiss".into(), 2));
    assert_eq!(search(&mut h, "PRAXIS"), ("Dr. Weiss".into(), 2));
    assert_eq!(search(&mut h, "fridays"), ("Dr. Weiss".into(), 2));
    assert_eq!(search(&mut h, "plum"), ("Plumber".into(), 2));
    // A number is found however it is written.
    assert_eq!(search(&mut h, "3012"), ("Dr. Weiss".into(), 2));
    assert_eq!(search(&mut h, "nothing like it"), (String::new(), 2));
    assert_eq!(search(&mut h, "  "), ("Dr. Weiss,Plumber".into(), 2));
}

#[test]
fn contacts_follow_the_space_switcher() {
    let mut h = Harness::new();
    h.http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", Role::Owner));
    h.http
        .contacts
        .lock()
        .unwrap()
        .put("Shared", TaskSpace::Household(7));
    h.http
        .contacts
        .lock()
        .unwrap()
        .put("Mine", TaskSpace::Personal);
    h.online();
    h.settle();
    assert_eq!(names(&h.view().contacts.unwrap().rows), ["Mine"]);
    h.dispatch(Event::SelectSpace { household: Some(7) });
    h.settle();
    let contacts = h.view().contacts.unwrap();
    assert_eq!(names(&contacts.rows), ["Shared"]);
    add_contact(&mut h, "New here", None, None);
    let stored = h.http.contacts.lock().unwrap().list.clone();
    assert!(
        stored
            .iter()
            .any(|c| c.fields.name == "New here" && c.space == TaskSpace::Household(7))
    );
}

#[test]
fn a_contact_changed_or_deleted_elsewhere_arrives_at_the_next_tick() {
    let mut h = Harness::new();
    h.online();
    let live = |version, name: &str, deleted| Contact {
        id: 5,
        space: TaskSpace::Personal,
        fields: ContactFields {
            name: name.into(),
            ..ContactFields::default()
        },
        deleted,
        version,
    };
    h.server_has_contact(live(3, "Live", false));
    assert_eq!(names(&h.view().contacts.unwrap().rows), ["Live"]);
    // A newer deletion removes it.
    h.server_has_contact(live(4, "", true));
    assert!(h.view().contacts.unwrap().rows.is_empty());
}

#[test]
fn a_lost_reply_followed_by_a_retry_leaves_one_contact() {
    let mut h = Harness::new();
    h.online();
    *h.http.lose_replies.lock().unwrap() = true;
    add_contact(&mut h, "Ann", None, None);
    assert_eq!(h.http.contacts.lock().unwrap().list.len(), 1);
    *h.http.lose_replies.lock().unwrap() = false;
    h.advance(Duration::from_secs(10));
    assert_eq!(h.http.contacts.lock().unwrap().list.len(), 1);
    let contacts = h.view().contacts.unwrap();
    assert_eq!((contacts.sync.waiting, contacts.rows.len()), (0, 1));
}

// ---- inventory --------------------------------------------------------------

fn add_item(h: &mut Harness, name: &str, place: Option<&str>, quantity: u32) {
    h.dispatch(Event::AddItem {
        name: name.into(),
        place: place.map(str::to_owned),
        quantity,
        note: None,
    });
}

fn item_names(h: &Harness) -> Vec<String> {
    h.view()
        .inventory
        .unwrap()
        .rows
        .into_iter()
        .map(|row| row.name)
        .collect()
}

fn item_search(h: &mut Harness, query: &str) -> Vec<String> {
    h.dispatch(Event::SetInventorySearch {
        query: query.into(),
    });
    item_names(h)
}

#[test]
fn items_made_edited_and_deleted_offline_survive_a_restart_and_reach_the_server() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let store = MemoryStore::default();
    let mut h = Harness::with_stores(config(), keychain.clone(), store.clone());
    h.dispatch(Event::Init);
    h.server_down();
    add_item(&mut h, " Drill ", Some("Cellar"), 1);
    add_item(&mut h, "Ladder", None, 1);
    add_item(&mut h, "Old lamp", None, 3);
    h.advance(Duration::from_millis(400));
    let stock = h.view().inventory.unwrap();
    assert_eq!(item_names(&h), ["Drill", "Ladder", "Old lamp"]);
    assert!(stock.sync.offline && stock.sync.waiting == 3);
    h.dispatch(Event::EditItem {
        id: stock.rows[0].id.clone(),
        name: "Drill".into(),
        place: Some("Garage".into()),
        quantity: 2,
        note: None,
    });
    h.dispatch(Event::DeleteItem {
        id: stock.rows[2].id.clone(),
    });
    drop(h);

    // The app starts again, still without a network: the changes are there.
    let mut h = Harness::with_stores(config(), keychain, store);
    *h.http.unreachable.lock().unwrap() = true;
    h.dispatch(Event::Init);
    h.advance(Duration::from_millis(400));
    let stock = h.view().inventory.unwrap();
    assert_eq!(item_names(&h), ["Drill", "Ladder"]);
    assert_eq!(stock.rows[0].place.as_deref(), Some("Garage"));
    assert_eq!(stock.rows[0].quantity, 2);

    // Back online: everything reaches the server, once.
    *h.http.unreachable.lock().unwrap() = false;
    for _ in 0..6 {
        h.advance(Duration::from_secs(10));
    }
    let stored = h.http.inventory.lock().unwrap().list.clone();
    assert_eq!(stored.len(), 3);
    assert_eq!(stored.iter().filter(|i| i.deleted).count(), 1);
    assert_eq!(h.view().inventory.unwrap().sync.waiting, 0);
}

#[test]
fn an_item_is_found_only_when_every_typed_word_matches_its_name_place_or_note() {
    let mut h = Harness::new();
    h.online();
    add_item(&mut h, "Drill", Some("Cellar shelf"), 1);
    add_item(&mut h, "Drill bits", Some("Garage"), 1);
    h.dispatch(Event::AddItem {
        name: "Tent".into(),
        place: Some("Attic".into()),
        quantity: 1,
        note: Some("Borrowed drill stand".into()),
    });
    assert_eq!(
        item_search(&mut h, "drill"),
        ["Drill", "Drill bits", "Tent"]
    );
    assert_eq!(item_search(&mut h, "drill cellar"), ["Drill"]);
    assert_eq!(item_search(&mut h, "GARAGE  drill"), ["Drill bits"]);
    assert_eq!(item_search(&mut h, "attic stand"), ["Tent"]);
    assert!(item_search(&mut h, "drill attic cellar").is_empty());
    // The count ignores the search.
    assert_eq!(h.view().inventory.unwrap().total, 3);
    assert_eq!(item_search(&mut h, "  ").len(), 3);
}

#[test]
fn an_item_without_a_name_or_with_a_bad_quantity_is_refused_and_nothing_is_queued() {
    let mut h = Harness::new();
    h.online();
    for (name, quantity) in [("  ", 1), ("Drill", 0), ("Drill", 1_000_001)] {
        add_item(&mut h, name, None, quantity);
        assert!(h.view().error.is_some(), "{name:?} {quantity}");
        assert_eq!(h.view().inventory.unwrap().sync.waiting, 0);
        h.dispatch(Event::DismissError);
    }
    assert!(item_names(&h).is_empty());
    add_item(&mut h, "Drill", None, 1);
    let id = h.view().inventory.unwrap().rows[0].id.clone();
    h.dispatch(Event::EditItem {
        id,
        name: "Drill".into(),
        place: None,
        quantity: 0,
        note: None,
    });
    assert!(h.view().error.is_some());
}

#[test]
fn the_inventory_follows_the_space_switcher() {
    let mut h = Harness::new();
    h.http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", Role::Owner));
    {
        let mut stock = h.http.inventory.lock().unwrap();
        stock.put("Shared", TaskSpace::Household(7));
        stock.put("Mine", TaskSpace::Personal);
    }
    h.online();
    h.settle();
    assert_eq!(item_names(&h), ["Mine"]);
    h.dispatch(Event::SelectSpace { household: Some(7) });
    h.settle();
    assert_eq!(item_names(&h), ["Shared"]);
    add_item(&mut h, "New here", None, 1);
    let stored = h.http.inventory.lock().unwrap().list.clone();
    assert!(
        stored
            .iter()
            .any(|i| i.fields.name == "New here" && i.space == TaskSpace::Household(7))
    );
}

#[test]
fn a_lost_reply_followed_by_a_retry_leaves_one_item() {
    let mut h = Harness::new();
    h.online();
    *h.http.lose_replies.lock().unwrap() = true;
    add_item(&mut h, "Ann's bike", None, 1);
    assert_eq!(h.http.inventory.lock().unwrap().list.len(), 1);
    *h.http.lose_replies.lock().unwrap() = false;
    h.advance(Duration::from_secs(10));
    assert_eq!(h.http.inventory.lock().unwrap().list.len(), 1);
    let stock = h.view().inventory.unwrap();
    assert_eq!((stock.sync.waiting, stock.rows.len()), (0, 1));
}

// ---- notes ------------------------------------------------------------------

use protocol::note::Note;

fn add_note(h: &mut Harness, title: Option<&str>, text: Option<&str>) {
    h.dispatch(Event::AddNote {
        title: title.map(Into::into),
        text: text.map(Into::into),
    });
}

fn headings(h: &Harness) -> Vec<String> {
    h.view()
        .notes
        .unwrap()
        .rows
        .into_iter()
        .map(|r| r.heading)
        .collect()
}

#[test]
fn a_note_needs_a_title_or_text_and_is_listed_newest_first_with_a_stand_in_title() {
    let mut h = Harness::new();
    h.online();
    add_note(&mut h, Some("  "), None);
    assert!(h.view().error.is_some(), "nothing to save is reported");
    assert!(headings(&h).is_empty());
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);

    add_note(
        &mut h,
        None,
        Some("Wi-Fi hint\nthe password is on the fridge"),
    );
    h.advance(Duration::from_secs(60));
    add_note(&mut h, Some("Packing"), Some("towel"));
    let rows = h.view().notes.unwrap().rows;
    // Newest first; the first line stands in for a missing title and is not
    // repeated below it.
    assert_eq!(rows[0].heading, "Packing");
    assert_eq!(rows[0].snippet.as_deref(), Some("towel"));
    assert_eq!(rows[1].heading, "Wi-Fi hint");
    assert_eq!(
        rows[1].snippet.as_deref(),
        Some("the password is on the fridge")
    );
    assert!(rows[1].title.is_none());
}

#[test]
fn searching_finds_a_word_from_the_body_or_title() {
    let mut h = Harness::new();
    h.online();
    add_note(&mut h, Some("Trip"), Some("pack the Sunscreen"));
    add_note(&mut h, Some("Wi-Fi"), Some("kiesel"));
    h.dispatch(Event::SetNoteSearch {
        query: "sunscreen".into(),
    });
    assert_eq!(headings(&h), ["Trip"]);
    h.dispatch(Event::SetNoteSearch {
        query: "wi-fi".into(),
    });
    assert_eq!(headings(&h), ["Wi-Fi"]);
    h.dispatch(Event::SetNoteSearch {
        query: "nothing like it".into(),
    });
    let view = h.view().notes.unwrap();
    assert!(view.rows.is_empty() && view.searching);
    h.dispatch(Event::SetNoteSearch { query: "".into() });
    assert_eq!(headings(&h).len(), 2);
}

#[test]
fn notes_made_edited_and_deleted_offline_survive_a_restart_and_reach_the_server() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let store = MemoryStore::default();
    let mut h = Harness::with_stores(config(), keychain.clone(), store.clone());
    // Seen online once, so the device knows whose data it holds.
    h.dispatch(Event::Init);
    h.server_down();
    add_note(&mut h, Some("Keep"), Some("first"));
    add_note(&mut h, Some("Drop"), None);
    let rows = h.view().notes.unwrap().rows;
    h.dispatch(Event::EditNote {
        id: rows[1].id.clone(),
        title: Some("Keep".into()),
        text: Some("second".into()),
    });
    h.dispatch(Event::DeleteNote {
        id: rows[0].id.clone(),
    });
    h.advance(Duration::from_millis(400));
    let view = h.view();
    let (notes, sync) = (view.notes.unwrap(), view.tasks.unwrap().sync);
    assert_eq!(notes.rows.len(), 1);
    assert_eq!(notes.rows[0].text.as_deref(), Some("second"));
    assert!(sync.offline && sync.waiting == 4 && notes.rows[0].waiting);
    drop(h);

    // The app starts again, still without a network: the note is there.
    let mut h = Harness::with_stores(config(), keychain, store);
    *h.http.unreachable.lock().unwrap() = true;
    h.dispatch(Event::Init);
    assert_eq!(h.view().notes.unwrap().rows.len(), 1);

    // Back online: the changes go to the server in order.
    *h.http.unreachable.lock().unwrap() = false;
    for _ in 0..6 {
        h.advance(Duration::from_secs(10));
    }
    let stored = h.http.notes.lock().unwrap().list.clone();
    assert_eq!(stored.len(), 2);
    assert!(!stored[0].deleted && stored[0].text.as_deref() == Some("second"));
    assert!(stored[1].deleted && stored[1].text.is_none());
    let view = h.view();
    let notes = view.notes.unwrap();
    assert_eq!(view.tasks.unwrap().sync.waiting, 0);
    assert_eq!(notes.rows.len(), 1, "one row, not a local and a server one");
    assert!(!notes.rows[0].waiting);
}

#[test]
fn a_lost_reply_followed_by_a_retry_leaves_one_note() {
    let mut h = Harness::new();
    h.online();
    *h.http.lose_replies.lock().unwrap() = true;
    add_note(&mut h, Some("Once"), None);
    assert_eq!(h.http.notes.lock().unwrap().list.len(), 1, "it arrived");
    *h.http.lose_replies.lock().unwrap() = false;
    h.advance(Duration::from_secs(10));
    assert_eq!(h.http.notes.lock().unwrap().list.len(), 1);
    let view = h.view();
    assert_eq!(
        (
            view.tasks.unwrap().sync.waiting,
            view.notes.unwrap().rows.len()
        ),
        (0, 1)
    );
}

#[test]
fn a_note_changed_or_deleted_elsewhere_arrives_at_the_next_tick() {
    let mut h = Harness::new();
    let note = h.http.notes.lock().unwrap().put(Some("Old"), None, 10);
    h.online();
    h.settle();
    assert_eq!(headings(&h), ["Old"]);
    let live = Note {
        id: 7,
        title: Some("Live".into()),
        created: 20,
        version: 50,
        ..note.clone()
    };
    let live_copy = live.clone();
    h.server_has_note(live);
    assert_eq!(headings(&h), ["Live", "Old"]);
    // A deletion elsewhere removes it.
    let gone = Note {
        title: None,
        deleted: true,
        version: 60,
        ..live_copy
    };
    h.server_has_note(gone);
    assert_eq!(headings(&h), ["Old"]);
}

#[test]
fn a_note_change_the_server_refuses_for_good_is_dropped_and_reported() {
    let mut h = Harness::new();
    h.http.notes.lock().unwrap().put(Some("Old"), None, 1);
    h.online();
    h.settle();
    let row = h.view().notes.unwrap().rows[0].clone();
    // Someone else deleted it on the server's side.
    h.http.notes.lock().unwrap().list.clear();
    h.dispatch(Event::EditNote {
        id: row.id,
        title: Some("New".into()),
        text: None,
    });
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
    assert!(h.view().error.is_some());
}

// ---- recurring tasks --------------------------------------------------------

const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(24 * 3600);

fn add_routine(h: &mut Harness, title: &str, every_days: u16) {
    h.dispatch(Event::AddRoutine {
        title: title.into(),
        note: None,
        kind: app_core::RepeatKind::Plant,
        every_days,
    });
}

fn routine_titles(rows: &[app_core::RoutineRow]) -> Vec<&str> {
    rows.iter()
        .filter(|r| r.due_now)
        .map(|r| r.title.as_str())
        .collect()
}

#[test]
fn a_new_recurring_task_is_due_at_once_and_a_check_hides_it_for_its_interval() {
    let mut h = Harness::new();
    h.online();
    add_routine(&mut h, "Ficus", 3);
    let tasks = h.view().tasks.unwrap();
    assert_eq!(routine_titles(&tasks.routines_today), ["Ficus"]);
    assert_eq!(tasks.routines_today[0].late_days, 0);
    // A plain list is not where it shows.
    assert!(tasks.home.is_empty() && tasks.today.is_empty());

    // Checked late in the evening on day 0: the hour makes no difference.
    h.advance(23 * HOUR + Duration::from_secs(1800));
    let id = tasks.routines_today[0].id.clone();
    h.dispatch(Event::CheckRoutine { id });
    let tasks = h.view().tasks.unwrap();
    assert!(tasks.routines_today.is_empty());
    assert!(!tasks.routines[0].due_now && tasks.routines[0].can_undo);
    assert_eq!(tasks.routines[0].due.as_deref(), Some("1970-01-04"));

    // Nobody sends an event: the day changing is enough to move the lists.
    h.advance(DAY + HOUR);
    assert!(h.view().tasks.unwrap().routines_today.is_empty());
    // 23:30 on the third day after the check's day: still hidden.
    h.advance(23 * HOUR);
    assert!(h.view().tasks.unwrap().routines_today.is_empty());
    // Past midnight, the fourth day, it is due again.
    h.advance(HOUR);
    let tasks = h.view().tasks.unwrap();
    assert_eq!(routine_titles(&tasks.routines_today), ["Ficus"]);
}

#[test]
fn a_recurring_task_that_is_late_says_by_how_many_days_and_comes_first() {
    let mut h = Harness::new();
    h.online();
    // The fake clock stands at 1 January 1970.
    for (title, checked) in [
        ("fresh", Some("1969-12-31")),
        ("late", Some("1969-12-20")),
        ("never", None),
    ] {
        let task = h.http.tasks.lock().unwrap().put_routine(title, 3, checked);
        h.server_has_task(task);
    }
    let tasks = h.view().tasks.unwrap();
    // Due on 12-23, so nine days late; "never" is due today.
    assert_eq!(routine_titles(&tasks.routines_today), ["late", "never"]);
    assert_eq!(tasks.routines_today[0].late_days, 9);
    assert!(tasks.routines_today[0].status_text.contains('9'));
    assert_eq!(tasks.routines_today[1].late_days, 0);
    // "Later" lists what is not due yet, after what is.
    let all: Vec<&str> = tasks.routines.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(all, ["late", "never", "fresh"]);
}

#[test]
fn a_check_works_offline_can_be_taken_back_and_reaches_the_server_once() {
    let mut h = Harness::new();
    h.online();
    let task = h.http.tasks.lock().unwrap().put_routine("Cat", 2, None);
    h.server_has_task(task);
    *h.http.unreachable.lock().unwrap() = true;
    let id = h.view().tasks.unwrap().routines[0].id.clone();
    h.dispatch(Event::CheckRoutine { id: id.clone() });
    h.advance(Duration::from_millis(400));
    let row = h.view().tasks.unwrap().routines[0].clone();
    assert!(!row.due_now && row.waiting);
    h.dispatch(Event::UncheckRoutine { id: id.clone() });
    let row = h.view().tasks.unwrap().routines[0].clone();
    assert!(row.due_now && !row.can_undo);
    h.dispatch(Event::CheckRoutine { id });
    *h.http.unreachable.lock().unwrap() = false;
    h.advance(Duration::from_secs(60));
    let stored = h.http.tasks.lock().unwrap().list[0].clone();
    assert_eq!(
        stored.repeat.unwrap().checked.as_deref(),
        Some("1970-01-01")
    );
    assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
}

#[test]
fn a_change_of_the_clocks_does_not_move_a_due_day() {
    let mut h = Harness::new();
    h.online();
    add_routine(&mut h, "Filter", 30);
    h.advance(12 * HOUR);
    let id = h.view().tasks.unwrap().routines[0].id.clone();
    h.dispatch(Event::CheckRoutine { id });
    let before = h.view().tasks.unwrap().routines[0].due.clone();
    // The device moves its offset by an hour, as at a change to summer time.
    h.dispatch(Event::SetDeviceRegion {
        locale: "de-DE".into(),
        utc_offset_minutes: 120,
    });
    let after = h.view().tasks.unwrap().routines[0].due.clone();
    assert_eq!(before, after);
    assert_eq!(before.as_deref(), Some("1970-01-31"));
}

#[test]
fn a_recurring_task_can_be_edited_and_deleted() {
    let mut h = Harness::new();
    h.online();
    add_routine(&mut h, "Ficus", 3);
    let id = h.view().tasks.unwrap().routines[0].id.clone();
    h.dispatch(Event::UpdateRoutine {
        id: id.clone(),
        title: " Fig ".into(),
        note: Some("morning".into()),
        kind: app_core::RepeatKind::Pet,
        every_days: 7,
    });
    let row = h.view().tasks.unwrap().routines[0].clone();
    assert_eq!((row.title.as_str(), row.every_days), ("Fig", 7));
    assert_eq!(row.kind, app_core::RepeatKind::Pet);
    // The filter shows one kind.
    h.dispatch(Event::SetRoutineFilter {
        kind: Some(app_core::RepeatKind::Plant),
    });
    assert!(h.view().tasks.unwrap().routines.is_empty());
    h.dispatch(Event::SetRoutineFilter { kind: None });
    // A bad interval changes nothing and says why.
    h.dispatch(Event::UpdateRoutine {
        id: id.clone(),
        title: "Fig".into(),
        note: None,
        kind: app_core::RepeatKind::Pet,
        every_days: 366,
    });
    assert!(h.view().error.is_some());
    assert_eq!(h.view().tasks.unwrap().routines[0].every_days, 7);
    h.dispatch(Event::DeleteTask { id });
    assert!(h.view().tasks.unwrap().routines.is_empty());
    h.advance(Duration::from_secs(60));
    assert!(h.http.tasks.lock().unwrap().list[0].deleted);
}

#[test]
fn bad_intervals_make_no_recurring_task() {
    let mut h = Harness::new();
    h.online();
    for every_days in [0, 366] {
        add_routine(&mut h, "x", every_days);
        assert!(h.view().error.is_some(), "{every_days}");
        assert_eq!(h.view().tasks.unwrap().sync.waiting, 0);
        h.dispatch(Event::DismissError);
    }
}

// ---- calendar ---------------------------------------------------------------

fn add_entry(h: &mut Harness, household: Option<u64>, title: &str, day: &str) {
    h.dispatch(Event::AddEntry {
        household,
        title: title.into(),
        color: "money".into(),
        day: day.into(),
    });
}

fn entry_titles(rows: &[app_core::EntryRow]) -> Vec<&str> {
    rows.iter().map(|row| row.title.as_str()).collect()
}

#[test]
fn entries_made_changed_and_deleted_offline_survive_a_restart_and_reach_the_server() {
    let keychain = MemoryStore::default();
    keychain.insert("session_token", "saved");
    let store = MemoryStore::default();
    let mut h = Harness::with_stores(config(), keychain.clone(), store.clone());
    // Seen online once, so the device knows whose data it holds.
    h.dispatch(Event::Init);
    h.server_down();
    add_entry(&mut h, None, " Dentist ", "1970-01-05");
    add_entry(&mut h, None, "Birthday", "1970-01-06");
    h.advance(Duration::from_millis(400));
    let view = h.view().calendar.unwrap();
    assert!(view.sync.offline && view.sync.waiting == 2);
    let day = |view: &app_core::CalendarView, day: &str| {
        view.cells.iter().find(|c| c.day == day).cloned().unwrap()
    };
    assert_eq!(day(&view, "1970-01-05").markers, ["money"]);

    // Changing one that was not sent yet changes what is sent; deleting the
    // other sends nothing.
    h.dispatch(Event::SelectDay {
        day: "1970-01-05".into(),
    });
    let row = h.view().calendar.unwrap().selected.unwrap().entries[0].clone();
    assert_eq!(row.title, "Dentist");
    h.dispatch(Event::EditEntry {
        id: row.id.clone(),
        title: "Dentist at 9".into(),
        color: "home".into(),
        day: "1970-01-07".into(),
    });
    let view = h.view().calendar.unwrap();
    assert_eq!(
        view.sync.waiting, 2,
        "an edit of an unsent entry is no change"
    );
    assert!(day(&view, "1970-01-05").markers.is_empty());
    assert_eq!(day(&view, "1970-01-07").markers, ["home"]);
    h.dispatch(Event::SelectDay {
        day: "1970-01-06".into(),
    });
    let birthday = h.view().calendar.unwrap().selected.unwrap().entries[0]
        .id
        .clone();
    h.dispatch(Event::DeleteEntry { id: birthday });
    assert_eq!(h.view().calendar.unwrap().sync.waiting, 1);
    drop(h);

    let mut h = Harness::with_stores(config(), keychain, store);
    *h.http.unreachable.lock().unwrap() = true;
    h.dispatch(Event::Init);
    h.advance(Duration::from_millis(400));
    assert_eq!(h.view().calendar.unwrap().sync.waiting, 1);

    *h.http.unreachable.lock().unwrap() = false;
    for _ in 0..6 {
        h.advance(Duration::from_secs(10));
    }
    let stored = h.http.calendar.lock().unwrap().list.clone();
    assert_eq!(stored.len(), 1);
    assert_eq!(
        (
            stored[0].title.as_str(),
            stored[0].day.as_str(),
            stored[0].color.as_str()
        ),
        ("Dentist at 9", "1970-01-07", "home")
    );
    let view = h.view().calendar.unwrap();
    assert_eq!(view.sync.waiting, 0);
    assert_eq!(view.cells.iter().map(|c| c.markers.len()).sum::<usize>(), 1);
}

#[test]
fn changing_and_deleting_a_sent_entry_goes_to_the_server() {
    let mut h = Harness::new();
    h.online();
    add_entry(&mut h, None, "Dentist", "1970-01-05");
    h.dispatch(Event::SelectDay {
        day: "1970-01-05".into(),
    });
    let row = h.view().calendar.unwrap().selected.unwrap().entries[0].clone();
    assert!(!row.waiting);
    h.dispatch(Event::EditEntry {
        id: row.id.clone(),
        title: "Dentist".into(),
        color: "money".into(),
        day: "1970-01-08".into(),
    });
    assert_eq!(h.http.calendar.lock().unwrap().list[0].day, "1970-01-08");
    h.dispatch(Event::DeleteEntry { id: row.id });
    assert!(h.http.calendar.lock().unwrap().list[0].deleted);
    let view = h.view().calendar.unwrap();
    assert!(view.cells.iter().all(|c| c.markers.is_empty()));
}

#[test]
fn the_month_starts_on_monday_marks_three_entries_and_moves() {
    let mut h = Harness::new();
    h.online();
    // The fake clock stands on Thursday 1 January 1970.
    for title in ["a", "b", "c", "d", "e"] {
        add_entry(&mut h, None, title, "1970-01-12");
    }
    let view = h.view().calendar.unwrap();
    assert_eq!(view.weekdays.len(), 7);
    assert_eq!(view.cells.len() % 7, 0);
    assert_eq!(view.cells[0].day, "1969-12-29", "a Monday, before the 1st");
    assert!(!view.cells[0].in_month && view.cells[3].in_month);
    assert!(view.cells[3].today && view.on_today);
    let busy = view.cells.iter().find(|c| c.day == "1970-01-12").unwrap();
    assert_eq!((busy.markers.len(), busy.more), (3, 2));
    assert!(busy.label.contains('5'), "the label says how many");

    h.dispatch(Event::CalendarMonth { delta: 1 });
    let view = h.view().calendar.unwrap();
    assert_eq!(view.month, "1970-02");
    assert!(!view.on_today);
    h.dispatch(Event::CalendarMonth { delta: -2 });
    assert_eq!(h.view().calendar.unwrap().month, "1969-12");
    h.dispatch(Event::CalendarToday);
    let view = h.view().calendar.unwrap();
    assert_eq!(view.month, "1970-01");
    assert_eq!(view.selected.unwrap().day, "1970-01-01");
}

#[test]
fn tapping_a_day_lists_its_entries_and_tapping_it_again_puts_it_away() {
    let mut h = Harness::new();
    h.online();
    add_entry(&mut h, None, "Dentist", "1970-01-05");
    let tap = |h: &mut Harness| {
        h.dispatch(Event::SelectDay {
            day: "1970-01-05".into(),
        });
        h.view().calendar.unwrap().selected
    };
    let detail = tap(&mut h).unwrap();
    assert_eq!(entry_titles(&detail.entries), ["Dentist"]);
    assert!(tap(&mut h).is_none());
    // Nothing that is not a day selects anything.
    h.dispatch(Event::SelectDay { day: "soon".into() });
    assert!(h.view().calendar.unwrap().selected.is_none());
}

#[test]
fn personal_and_household_entries_show_together_and_name_their_owner() {
    let mut h = Harness::new();
    h.http
        .households
        .lock()
        .unwrap()
        .push(household(7, "Maple Street", Role::Member));
    h.online();
    h.settle();
    add_entry(&mut h, None, "Mine", "1970-01-01");
    add_entry(&mut h, Some(7), "Shared", "1970-01-01");
    let theirs = h
        .http
        .calendar
        .lock()
        .unwrap()
        .put(2, "Bo's party", "cooking", "1970-01-02");
    h.server_has_entry(theirs);

    let view = h.view().calendar.unwrap();
    assert_eq!(entry_titles(&view.today), ["Mine", "Shared"]);
    assert_eq!(entry_titles(&view.tomorrow), ["Bo's party"]);
    assert_eq!(view.today[0].owner, "@ada");
    assert_eq!(view.today[0].space, "Personal");
    assert_eq!(view.today[1].space, "Maple Street");
    assert_eq!(view.tomorrow[0].owner, "@bo");
    // Colour comes with its name, so it is never the only sign.
    assert!(!view.tomorrow[0].color_name.is_empty());
    assert_eq!(view.spaces.len(), 2);

    // Somebody not in the household cannot put an entry in it.
    add_entry(&mut h, Some(99), "Nope", "1970-01-01");
    assert!(h.view().error.is_some());
    assert_eq!(h.view().calendar.unwrap().sync.waiting, 0);
}

#[test]
fn an_entry_deleted_elsewhere_disappears() {
    let mut h = Harness::new();
    h.online();
    let entry = h
        .http
        .calendar
        .lock()
        .unwrap()
        .put(2, "Party", "home", "1970-01-03");
    h.server_has_entry(entry.clone());
    assert_eq!(
        h.view()
            .calendar
            .unwrap()
            .cells
            .iter()
            .filter(|c| !c.markers.is_empty())
            .count(),
        1
    );
    let gone = protocol::calendar::CalendarEntry {
        deleted: true,
        title: String::new(),
        version: entry.version + 1,
        ..entry.clone()
    };
    h.server_has_entry(gone);
    assert!(
        h.view()
            .calendar
            .unwrap()
            .cells
            .iter()
            .all(|c| c.markers.is_empty())
    );
}

#[test]
fn a_day_does_not_move_with_the_time_zone() {
    let mut h = Harness::new();
    h.online();
    add_entry(&mut h, None, "Birthday", "1970-01-01");
    let on_day = |h: &Harness| {
        let view = h.view().calendar.unwrap();
        view.cells
            .iter()
            .filter(|c| !c.markers.is_empty())
            .map(|c| c.day.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(on_day(&h), ["1970-01-01"]);
    for offset in [-12 * 60, 14 * 60] {
        h.dispatch(Event::SetDeviceRegion {
            locale: "en".into(),
            utc_offset_minutes: offset,
        });
        // Only what counts as today moves; the entry stays on its date.
        assert!(
            on_day(&h) == ["1970-01-01"] || h.view().calendar.is_some_and(|v| v.month != "1970-01")
        );
    }
}

#[test]
fn bad_entry_input_makes_no_entry() {
    let mut h = Harness::new();
    h.online();
    for (title, color, day) in [
        ("  ", "money", "1970-01-05"),
        ("x", "pink", "1970-01-05"),
        ("x", "money", "1970-02-31"),
        ("x", "money", "+1970-01-05"),
    ] {
        h.dispatch(Event::AddEntry {
            household: None,
            title: title.into(),
            color: color.into(),
            day: day.into(),
        });
        assert!(h.view().error.is_some(), "{title:?} {color} {day}");
        h.dispatch(Event::DismissError);
    }
    assert_eq!(h.view().calendar.unwrap().sync.waiting, 0);
    assert!(h.http.calendar.lock().unwrap().list.is_empty());
}

#[test]
fn home_opens_on_its_overview_and_a_section_can_be_left_again() {
    let mut h = Harness::new();
    h.online();
    h.dispatch(Event::Navigate {
        to: Destination::Home,
    });
    assert_eq!(h.view().home_section, None);

    h.dispatch(Event::OpenHomeSection {
        section: Some(HomeSection::Notes),
    });
    assert_eq!(h.view().destination, Destination::Home);
    assert_eq!(h.view().home_section, Some(HomeSection::Notes));

    // Another screen and back lands on the overview, not on the old page.
    h.dispatch(Event::Navigate {
        to: Destination::Money,
    });
    h.dispatch(Event::Navigate {
        to: Destination::Home,
    });
    assert_eq!(h.view().home_section, None);

    h.dispatch(Event::OpenHomeSection {
        section: Some(HomeSection::Calendar),
    });
    h.dispatch(Event::OpenHomeSection { section: None });
    assert_eq!(h.view().home_section, None);

    h.dispatch(Event::OpenHomeSection {
        section: Some(HomeSection::Tasks),
    });
    h.dispatch(Event::Logout);
    assert_eq!(h.view().home_section, None);
}

#[test]
fn the_settings_menu_lists_the_server_only_for_the_admin() {
    let mut h = Harness::new();
    assert!(h.view().settings_menu.is_empty(), "nothing before sign-in");
    h.online();
    let menu = h.view().settings_menu;
    assert!(menu.contains(&Destination::Admin));
    for category in [
        Destination::Profile,
        Destination::Appearance,
        Destination::Household,
        Destination::About,
    ] {
        assert!(menu.contains(&category), "{category:?}");
        // Every category opens, and the menu is the way back.
        h.dispatch(Event::Navigate { to: category });
        assert_eq!(h.view().destination, category);
        h.dispatch(Event::Navigate {
            to: Destination::Settings,
        });
        assert_eq!(h.view().destination, Destination::Settings);
    }
    assert!(!menu.contains(&Destination::Settings));

    let mut h = restoring_at("/");
    *h.http.session_admin.lock().unwrap() = false;
    h.release_session();
    let menu = h.view().settings_menu;
    assert!(!menu.is_empty() && !menu.contains(&Destination::Admin));
}
