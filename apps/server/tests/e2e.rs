//! The real application and real cores over loopback.

mod support;

use app_core::{
    ConnectionState, DeliveryStatus, Destination, Event, InviteStep, JoinStep, OnboardingStep,
    RegionSetting, RegistrationMode,
};
use laravel::testing::prelude::*;
use platform::{Http, HttpRequest, Method};
use platform_native::NativeHttp;
use protocol::household::{self, Household, HouseholdInviteRequest};
use protocol::rest::{
    CheckInviteRequest, CreatedInvite, InvitesResponse, LoginRequest, LoginResponse,
    RegisterRequest,
};
use protocol::{ErrorCode, PROTOCOL_VERSION, Uuid};
use support::{Client, PASSWORD, TestServer, client_config, details, step};

#[laravel::test]
async fn a_message_from_a_reaches_b_with_the_right_sequence_number(app: Application) {
    let server = TestServer::start(app).await;
    let mut a = Client::sign_in(&server, "ada").await;
    let mut b = Client::sign_in(&server, "bob").await;
    a.send("hello");
    a.wait_for_messages(&[("hello", 1)]).await;
    // Nobody pushes to b; it learns at its next poll.
    b.wait_for_messages(&[("hello", 1)]).await;
    assert_eq!(a.app.view().connection, ConnectionState::Online);
    assert_eq!(a.app.view().messages[0].status, DeliveryStatus::Sent);
}

async fn post(
    server: &TestServer,
    path: &str,
    bearer: Option<&str>,
    body: &str,
) -> platform::HttpResponse {
    NativeHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: Method::Post,
            url: format!("{}{path}", server.url),
            bearer: bearer.map(str::to_owned),
            json_body: Some(body.to_owned()),
        })
        .await
        .unwrap()
}

async fn login(server: &TestServer, name: &str) -> String {
    let body = serde_json::to_string(&RegisterRequest {
        invite: None,
        email: format!("{name}@example.org"),
        password: PASSWORD.into(),
    })
    .unwrap();
    let response = post(server, "/api/register", None, &body).await;
    assert_eq!(response.status, 200);
    serde_json::from_str::<LoginResponse>(&response.body)
        .unwrap()
        .token
}

#[laravel::test]
async fn rest_requires_a_session_and_reports_health(app: Application) {
    let server = TestServer::start(app).await;
    let http = NativeHttp::new().unwrap();
    let get = |path: &str, bearer: Option<&str>| {
        http.send(HttpRequest {
            method: Method::Get,
            url: format!("{}{path}", server.url),
            bearer: bearer.map(str::to_owned),
            json_body: None,
        })
    };
    assert_eq!(get("/health", None).await.unwrap().status, 200);
    assert_eq!(get("/api/channels", None).await.unwrap().status, 401);
    assert_eq!(
        get("/api/channels", Some("forged")).await.unwrap().status,
        401
    );
    let token = login(&server, "ada").await;
    assert_eq!(
        get("/api/channels", Some(&token)).await.unwrap().status,
        200
    );
    let missing = get("/api/channels/99/messages", Some(&token))
        .await
        .unwrap();
    assert_eq!(missing.status, 404);
    assert!(missing.body.contains("unknown_channel"));
}

#[laravel::test]
async fn only_the_first_account_gets_the_admin_page(app: Application) {
    let server = TestServer::fresh(app).await;
    let mut ada = Client::sign_in(&server, "ada").await;
    ada.app.dispatch(Event::OpenAddress {
        path: "/admin".into(),
    });
    ada.wait("show the setting", |vm| {
        vm.destination == Destination::Admin
            && vm
                .admin
                .as_ref()
                .is_some_and(|a| a.registration == Some(RegistrationMode::Invite))
    })
    .await;
    ada.app.dispatch(Event::SetRegistration {
        registration: RegistrationMode::Open,
    });
    ada.wait("open registration", |vm| {
        vm.admin
            .as_ref()
            .is_some_and(|a| a.registration == Some(RegistrationMode::Open) && !a.saving)
    })
    .await;

    let mut bob = Client::sign_in(&server, "bob").await;
    bob.app.dispatch(Event::OpenAddress {
        path: "/admin".into(),
    });
    let vm = bob.wait("find nothing", |vm| vm.not_found).await;
    assert!(vm.admin.is_none());
    // The server tells a client that is not the admin so, too.
    let dan = login(&server, "dan").await;
    let session = call(&server, Method::Get, "/api/session", &dan, None).await;
    assert_eq!(session.status, 200);
    assert!(
        session.body.contains(r#""is_admin":false"#),
        "{}",
        session.body
    );
}

#[laravel::test]
async fn the_session_check_names_the_account_and_refuses_other_versions(app: Application) {
    let server = TestServer::start(app).await;
    let ada = login(&server, "ada").await;
    let path = |version: u32| format!("{}?version={version}", protocol::rest::SESSION_PATH);

    let ok = call(&server, Method::Get, &path(PROTOCOL_VERSION), &ada, None).await;
    assert_eq!(ok.status, 200);
    let session: protocol::rest::SessionResponse = serde_json::from_str(&ok.body).unwrap();
    assert!(!session.is_admin);

    // A client from the future, or from before the oldest the server knows.
    for version in [PROTOCOL_VERSION + 1, 0] {
        let refused = call(&server, Method::Get, &path(version), &ada, None).await;
        assert_eq!(refused.status, 426);
        assert!(refused.body.contains("version_mismatch"));
    }
    // Without a token, or with one nobody holds, there is no session.
    let anonymous = NativeHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: Method::Get,
            url: format!("{}{}", server.url, protocol::rest::SESSION_PATH),
            bearer: None,
            json_body: None,
        })
        .await
        .unwrap();
    assert_eq!(anonymous.status, 401);
    let stranger = call(
        &server,
        Method::Get,
        protocol::rest::SESSION_PATH,
        "nope",
        None,
    )
    .await;
    assert_eq!(stranger.status, 401);
}

#[laravel::test]
async fn accounts_registration_setting_and_old_clients(app: Application) {
    let server = TestServer::fresh(app).await;
    let credentials = |email: &str, password: &str| {
        serde_json::to_string(&LoginRequest {
            email: email.into(),
            password: password.into(),
        })
        .unwrap()
    };
    let get = |path: &'static str, bearer: Option<String>| {
        let url = format!("{}{path}", server.url);
        async move {
            NativeHttp::new()
                .unwrap()
                .send(HttpRequest {
                    method: Method::Get,
                    url,
                    bearer,
                    json_body: None,
                })
                .await
                .unwrap()
        }
    };

    // The first registration is the admin, in the default `invite` mode.
    let first = post(
        &server,
        "/api/register",
        None,
        &credentials("ada@example.org", PASSWORD),
    )
    .await;
    assert_eq!(first.status, 200);
    let first: LoginResponse = serde_json::from_str(&first.body).unwrap();
    assert!(first.is_admin);
    let denied = post(
        &server,
        "/api/register",
        None,
        &credentials("bob@example.org", PASSWORD),
    )
    .await;
    assert_eq!(denied.status, 403);
    assert!(denied.body.contains("registration_closed"));

    // Wrong password and unknown email look the same.
    let wrong = post(
        &server,
        "/api/login",
        None,
        &credentials("ada@example.org", "not the one"),
    )
    .await;
    let unknown = post(
        &server,
        "/api/login",
        None,
        &credentials("who@example.org", PASSWORD),
    )
    .await;
    assert_eq!(wrong.status, 401);
    assert_eq!((wrong.status, &wrong.body), (unknown.status, &unknown.body));

    // Only the admin sees the setting; others get what a missing path gets.
    let settings = get("/api/admin/settings", Some(first.token.clone())).await;
    assert_eq!(settings.status, 200);
    assert!(settings.body.contains("invite"));
    let missing = get("/api/admin/nothing", Some(first.token.clone())).await;
    let anonymous = get("/api/admin/settings", None).await;
    assert_eq!(
        (anonymous.status, &anonymous.body),
        (missing.status, &missing.body)
    );

    // Opening registration takes effect at once, without a restart.
    let open = NativeHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: Method::Put,
            url: format!("{}/api/admin/settings", server.url),
            bearer: Some(first.token.clone()),
            json_body: Some(r#"{"registration":"open"}"#.into()),
        })
        .await
        .unwrap();
    assert_eq!(open.status, 200);
    let bob = post(
        &server,
        "/api/register",
        None,
        &credentials("bob@example.org", PASSWORD),
    )
    .await;
    assert_eq!(bob.status, 200);
    let bob: LoginResponse = serde_json::from_str(&bob.body).unwrap();
    assert!(!bob.is_admin);
    // Neither reading nor changing works for anyone but the admin, whatever
    // they send and however they ask.
    let call = |method, token: Option<&str>, body: &str| {
        NativeHttp::new().unwrap().send(HttpRequest {
            method,
            url: format!("{}/api/admin/settings", server.url),
            bearer: token.map(str::to_owned),
            json_body: Some(body.to_owned()),
        })
    };
    let invite = r#"{"registration":"invite"}"#;
    for token in [Some(bob.token.as_str()), None] {
        for (method, body) in [
            (Method::Get, ""),
            (Method::Put, invite),
            (Method::Put, "not settings"),
            (Method::Post, invite),
        ] {
            let refused = call(method, token, body).await.unwrap();
            assert_eq!(
                (refused.status, &refused.body),
                (missing.status, &missing.body)
            );
        }
    }
    let unreadable = call(Method::Put, Some(&first.token), "not settings")
        .await
        .unwrap();
    assert_eq!(unreadable.status, 400);
    let still = call(Method::Get, Some(&first.token), "").await.unwrap();
    assert!(still.body.contains("open"));

    // Closing registration takes effect at once too.
    let closed = call(Method::Put, Some(&first.token), invite).await.unwrap();
    assert_eq!(closed.status, 200);
    let late = post(
        &server,
        "/api/register",
        None,
        &credentials("cy@example.org", PASSWORD),
    )
    .await;
    assert_eq!(late.status, 403);

    // Changing the password: the old one stops working.
    let change = r#"{"current_password":"correct horse","new_password":"battery staple"}"#;
    assert_eq!(
        post(&server, "/api/password", Some(&bob.token), change)
            .await
            .status,
        204
    );
    let old = post(
        &server,
        "/api/login",
        None,
        &credentials("bob@example.org", PASSWORD),
    )
    .await;
    assert_eq!(old.status, 401);
    let new = post(
        &server,
        "/api/login",
        None,
        &credentials("bob@example.org", "battery staple"),
    )
    .await;
    assert_eq!(new.status, 200);

    // Signing out ends the session.
    assert_eq!(
        post(&server, "/api/logout", Some(&bob.token), "")
            .await
            .status,
        204
    );
    assert_eq!(get("/api/channels", Some(bob.token)).await.status, 401);

    // A client from before accounts is told to update.
    let old_client = post(&server, "/api/login", None, r#"{"username":"ada"}"#).await;
    assert_eq!(old_client.status, 426);
    assert!(old_client.body.contains("version_mismatch"));
}

/// A 1 by 1 PNG file in base64.
const PIXEL: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGO4sy4DAARcAfPkn5wvAAAAAElFTkSuQmCC";

#[laravel::test]
async fn a_profile_follows_its_owner_to_another_device(app: Application) {
    let server = TestServer::start(app).await;
    let ada = Client::sign_in(&server, "ada").await;
    ada.app.dispatch(Event::SetRegion {
        setting: RegionSetting::Currency,
        value: Some("CHF".into()),
    });
    ada.app
        .dispatch(Event::UploadPicture { data: PIXEL.into() });

    let mut ada = ada;
    ada.wait("save the picture", |vm| {
        vm.profile.as_ref().is_some_and(|p| p.has_picture)
    })
    .await;

    let mut phone = Client::new(client_config(&server));
    phone.app.dispatch(Event::Login {
        email: "ada@example.org".into(),
        password: PASSWORD.into(),
    });
    let vm = phone
        .wait("show the profile and its picture", |vm| {
            vm.profile
                .as_ref()
                .is_some_and(|p| p.picture_revision != 0 && p.region.currency.selected == "CHF")
        })
        .await;
    assert_eq!(vm.onboarding, None, "a complete profile needs no wizard");
    assert!(phone.app.picture().is_some());
}

#[laravel::test]
async fn a_second_claim_on_a_handle_is_refused(app: Application) {
    let server = TestServer::start(app).await;
    let _ada = Client::sign_in(&server, "ada").await;
    let mut eve = Client::new(client_config(&server));
    eve.app.dispatch(Event::Register {
        email: "eve@example.org".into(),
        password: PASSWORD.into(),
    });
    eve.wait("be welcomed", |vm| {
        step(vm) == Some(OnboardingStep::Welcome)
    })
    .await;
    eve.app.dispatch(Event::OnboardingNext);
    eve.app.dispatch(details(Some("ADA"), None));
    let vm = eve
        .wait("say that it is taken", |vm| {
            vm.profile
                .as_ref()
                .is_some_and(|p| p.errors.handle.is_some())
        })
        .await;
    assert_eq!(step(&vm), Some(OnboardingStep::Handle));
}

#[laravel::test]
async fn a_profile_is_for_its_owner_alone(app: Application) {
    let server = TestServer::start(app).await;
    let token = login(&server, "ada").await;
    let call = |method, path: &str, bearer: Option<&str>, body: Option<String>| {
        NativeHttp::new().unwrap().send(HttpRequest {
            method,
            url: format!("{}{path}", server.url),
            bearer: bearer.map(str::to_owned),
            json_body: body,
        })
    };
    let own = call(Method::Get, "/api/profile", Some(&token), None)
        .await
        .unwrap();
    assert_eq!(own.status, 200);
    let anonymous = call(Method::Get, "/api/profile", None, None).await.unwrap();
    assert_eq!(anonymous.status, 401);
    // Asking for someone else's looks like asking for nobody's.
    let someone = call(Method::Get, "/api/users/1/profile", Some(&token), None)
        .await
        .unwrap();
    let nobody = call(Method::Get, "/api/users/999/profile", Some(&token), None)
        .await
        .unwrap();
    assert_eq!(someone.status, 404);
    assert_eq!(
        (someone.status, &someone.body),
        (nobody.status, &nobody.body)
    );

    let upload = |size: usize| {
        let body = format!(r#"{{"data":"{}"}}"#, "A".repeat(size));
        call(
            Method::Put,
            "/api/profile/picture",
            Some(&token),
            Some(body),
        )
    };
    // More than a default request body, but within the picture's limit: the
    // file is read and found to be no picture.
    let read = upload(4 * 1024 * 1024).await.unwrap();
    assert_eq!(read.status, 400);
    assert!(read.body.contains("not_an_image"));
    let large = upload(8 * 1024 * 1024).await;
    // The server may close the connection before the whole body is sent.
    if let Ok(large) = large {
        assert_eq!(large.status, 413);
        assert!(large.body.contains("picture_too_large"));
    }
}

#[laravel::test]
async fn a_household_is_shared_by_link_and_closed_to_the_removed(app: Application) {
    let server = TestServer::start(app).await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;
    ada.app.dispatch(Event::CreateHousehold {
        name: "Maple Street".into(),
    });
    ada.wait("enter the household", |vm| {
        vm.spaces.as_ref().is_some_and(|s| s.household.is_some())
    })
    .await;
    ada.app.dispatch(Event::Navigate {
        to: Destination::Household,
    });
    ada.wait("list the members", |vm| {
        vm.spaces
            .as_ref()
            .and_then(|s| s.household.as_ref())
            .is_some_and(|h| h.members.is_some())
    })
    .await;
    ada.app
        .dispatch(Event::CreateHouseholdInvite { valid_days: 7 });
    let vm = ada
        .wait("show the link", |vm| {
            vm.spaces
                .as_ref()
                .and_then(|s| s.household.as_ref())
                .is_some_and(|h| h.share_link.is_some())
        })
        .await;
    let link = vm.spaces.unwrap().household.unwrap().share_link.unwrap();

    bob.app.dispatch(Event::OpenInviteLink { link });
    bob.wait("show the offer", |vm| {
        vm.join.as_ref().is_some_and(|j| j.step == JoinStep::Offer)
    })
    .await;
    bob.app.dispatch(Event::AcceptInvite);
    let vm = bob
        .wait("join and see the members", |vm| {
            vm.spaces
                .as_ref()
                .and_then(|s| s.household.as_ref())
                .is_some_and(|h| h.members.as_ref().is_some_and(|m| m.len() == 2))
        })
        .await;
    let household = vm.spaces.unwrap().household.unwrap();
    let me = vm.me.unwrap().id;

    // Ada removes Bob: the server refuses him from then on.
    ada.app.dispatch(Event::Navigate {
        to: Destination::Today,
    });
    ada.app.dispatch(Event::Navigate {
        to: Destination::Household,
    });
    ada.wait("see the new member", |vm| {
        vm.spaces
            .as_ref()
            .and_then(|s| s.household.as_ref())
            .and_then(|h| h.members.as_ref())
            .is_some_and(|m| m.len() == 2)
    })
    .await;
    ada.app.dispatch(Event::RemoveMember { user: me });
    ada.app.dispatch(Event::ConfirmHousehold);
    ada.wait("remove him", |vm| {
        vm.spaces
            .as_ref()
            .and_then(|s| s.household.as_ref())
            .and_then(|h| h.members.as_ref())
            .is_some_and(|m| m.len() == 1)
    })
    .await;

    // Looking again, Bob's app learns that he is out.
    bob.app.dispatch(Event::Navigate {
        to: Destination::Today,
    });
    bob.app.dispatch(Event::Navigate {
        to: Destination::Household,
    });
    bob.wait("fall back to the personal space", |vm| {
        vm.spaces
            .as_ref()
            .is_some_and(|s| s.household.is_none() && s.spaces.len() == 1)
    })
    .await;
    assert!(household.invites.is_none(), "a member gets no invites");
}

#[laravel::test]
async fn household_endpoints_answer_only_whom_they_should(app: Application) {
    let server = TestServer::fresh(app).await;
    let owner = login(&server, "ada").await;
    let call = |method, path: String, token: Option<&str>, body: &str| {
        let request = HttpRequest {
            method,
            url: format!("{}{path}", server.url),
            bearer: token.map(str::to_owned),
            json_body: Some(body.to_owned()),
        };
        async { NativeHttp::new().unwrap().send(request).await.unwrap() }
    };
    let made = call(
        Method::Post,
        household::HOUSEHOLDS_PATH.into(),
        Some(&owner),
        r#"{"name":"Maple Street"}"#,
    )
    .await;
    assert_eq!(made.status, 200);
    let home: Household = serde_json::from_str(&made.body).unwrap();
    let invite = call(
        Method::Post,
        household::invites_path(home.id),
        Some(&owner),
        "{}",
    )
    .await;
    assert_eq!(invite.status, 200);
    let invite: CreatedInvite = serde_json::from_str(&invite.body).unwrap();
    let body = serde_json::to_string(&HouseholdInviteRequest {
        token: invite.token.clone(),
    })
    .unwrap();

    // Anyone with the link sees what it offers; joining needs an account, and
    // the link creates none, even with registration closed or open.
    let preview = call(
        Method::Post,
        household::INVITE_CHECK_PATH.into(),
        None,
        &body,
    )
    .await;
    assert_eq!(preview.status, 200);
    assert!(preview.body.contains("Maple Street"));
    let accept = household::INVITE_ACCEPT_PATH;
    let anonymous = call(Method::Post, accept.into(), None, &body).await;
    assert_eq!(anonymous.status, 401);
    let registered = post(
        &server,
        "/api/register",
        None,
        &format!(
            r#"{{"email":"eve@example.org","password":"{PASSWORD}","invite":"{}"}}"#,
            invite.token
        ),
    )
    .await;
    assert_eq!(registered.status, 404, "not a server invite");

    // A stranger gets for a real household what they get for a missing one.
    let open = server_invite(&server, &owner).await;
    let stranger = post(
        &server,
        "/api/register",
        None,
        &serde_json::to_string(&RegisterRequest {
            email: "bob@example.org".into(),
            password: PASSWORD.into(),
            invite: Some(open),
        })
        .unwrap(),
    )
    .await;
    let stranger: LoginResponse = serde_json::from_str(&stranger.body).unwrap();
    for id in [home.id, 9999] {
        for (method, path, body) in [
            (Method::Get, household::household_path(id), ""),
            (Method::Post, household::invites_path(id), "{}"),
            (Method::Delete, household::invite_path(id, 1), ""),
            (
                Method::Delete,
                household::member_path(id, stranger.user.id),
                "",
            ),
        ] {
            let refused = call(method, path.clone(), Some(&stranger.token), body).await;
            assert_eq!(refused.status, 404, "{path}");
            assert!(refused.body.contains("not_found"), "{path}");
        }
    }
    let odd = call(
        Method::Get,
        "/api/households/not-a-number".into(),
        Some(&stranger.token),
        "",
    )
    .await;
    assert_eq!(odd.status, 404);

    let joined = call(Method::Post, accept.into(), Some(&stranger.token), &body).await;
    assert_eq!(joined.status, 200);
    let forbidden = call(
        Method::Post,
        household::invites_path(home.id),
        Some(&stranger.token),
        "{}",
    )
    .await;
    assert_eq!(forbidden.status, 403);
    let other = login_with(&server, &owner, "carol").await;
    let used = call(Method::Post, accept.into(), Some(&other), &body).await;
    assert_eq!(used.status, 410);
    assert!(used.body.contains("invite_used"));
}

/// A new server invite, as the admin makes it.
async fn server_invite(server: &TestServer, admin: &str) -> String {
    let made = post(server, "/api/admin/invites", Some(admin), "{}").await;
    assert_eq!(made.status, 200);
    serde_json::from_str::<CreatedInvite>(&made.body)
        .unwrap()
        .token
}

/// Registers through a server invite and returns the session.
async fn login_with(server: &TestServer, admin: &str, name: &str) -> String {
    let body = serde_json::to_string(&RegisterRequest {
        email: format!("{name}@example.org"),
        password: PASSWORD.into(),
        invite: Some(server_invite(server, admin).await),
    })
    .unwrap();
    let response = post(server, "/api/register", None, &body).await;
    assert_eq!(response.status, 200);
    serde_json::from_str::<LoginResponse>(&response.body)
        .unwrap()
        .token
}

#[laravel::test]
async fn the_admin_invites_a_person_by_link(app: Application) {
    let server = TestServer::fresh(app).await;
    let mut ada = Client::sign_in(&server, "ada").await;
    ada.app.dispatch(Event::OpenAddress {
        path: "/admin".into(),
    });
    ada.wait("list the invites", |vm| {
        vm.admin.as_ref().is_some_and(|a| a.invites.list.is_some())
    })
    .await;
    ada.app.dispatch(Event::CreateInvite { valid_days: 7 });
    let vm = ada
        .wait("show the link", |vm| {
            vm.admin
                .as_ref()
                .is_some_and(|a| a.invites.new_link.is_some())
        })
        .await;
    let link = vm.admin.unwrap().invites.new_link.unwrap();

    let mut bob = Client::new(client_config(&server));
    bob.app.dispatch(Event::Init);
    bob.app.dispatch(Event::OpenAddress { path: link.clone() });
    bob.wait("offer registration", |vm| {
        vm.invite
            .as_ref()
            .is_some_and(|i| i.step == InviteStep::Register)
    })
    .await;
    bob.app.dispatch(Event::Register {
        email: "bob@example.org".into(),
        password: PASSWORD.into(),
    });
    bob.wait("sign in", |vm| {
        vm.connection == ConnectionState::Online && vm.invite.is_none()
    })
    .await;

    let mut eve = Client::new(client_config(&server));
    eve.app.dispatch(Event::Init);
    eve.app.dispatch(Event::OpenAddress { path: link });
    eve.wait("refuse the used link", |vm| {
        vm.invite
            .as_ref()
            .is_some_and(|i| i.step == InviteStep::Refused)
    })
    .await;
}

#[laravel::test]
async fn invite_endpoints_answer_only_whom_they_should(app: Application) {
    let server = TestServer::fresh(app).await;
    let admin = login(&server, "ada").await;
    let call = |method, path: &str, token: Option<&str>, body: &str| {
        let request = HttpRequest {
            method,
            url: format!("{}{path}", server.url),
            bearer: token.map(str::to_owned),
            json_body: Some(body.to_owned()),
        };
        async { NativeHttp::new().unwrap().send(request).await.unwrap() }
    };
    let create = async || {
        let made = call(Method::Post, "/api/admin/invites", Some(&admin), "{}").await;
        assert_eq!(made.status, 200);
        serde_json::from_str::<CreatedInvite>(&made.body).unwrap()
    };
    let join = |email: &str, invite: Option<String>| {
        let body = serde_json::to_string(&RegisterRequest {
            email: email.into(),
            password: PASSWORD.into(),
            invite,
        })
        .unwrap();
        let server = &server;
        async move { post(server, "/api/register", None, &body).await }
    };
    let check = |token: &str| {
        let body = serde_json::to_string(&CheckInviteRequest {
            token: token.into(),
        })
        .unwrap();
        let server = &server;
        async move { post(server, "/api/invite", None, &body).await }
    };

    // Without a link nobody gets in; with one, once, even when two try at once.
    assert_eq!(join("bob@example.org", None).await.status, 403);
    let first = create().await;
    assert_eq!(check(&first.token).await.status, 204);
    let (bob, carol) = tokio::join!(
        join("bob@example.org", Some(first.token.clone())),
        join("carol@example.org", Some(first.token.clone())),
    );
    let (joined, late) = if bob.status == 200 {
        (bob, carol)
    } else {
        (carol, bob)
    };
    assert_eq!((joined.status, late.status), (200, 410));
    assert!(late.body.contains("invite_used"));
    let other: LoginResponse = serde_json::from_str(&joined.body).unwrap();

    let second = create().await;
    let listed = call(Method::Get, "/api/admin/invites", Some(&admin), "").await;
    assert!(!listed.body.contains(&second.token), "no token is listed");
    let listed: InvitesResponse = serde_json::from_str(&listed.body).unwrap();
    assert_eq!(listed.invites, std::slice::from_ref(&second.invite));

    // Anyone but the admin gets what a missing path gets, however they ask.
    let missing = call(Method::Get, "/api/admin/nothing", Some(&admin), "").await;
    let one = format!("/api/admin/invites/{}", second.invite.id);
    for token in [Some(other.token.as_str()), None] {
        for (method, path, body) in [
            (Method::Get, "/api/admin/invites", ""),
            (Method::Post, "/api/admin/invites", "{}"),
            (Method::Post, "/api/admin/invites", "not json"),
            (Method::Put, "/api/admin/invites", "{}"),
            (Method::Delete, one.as_str(), ""),
            (Method::Delete, "/api/admin/invites/not-a-number", ""),
            (Method::Get, one.as_str(), ""),
        ] {
            let refused = call(method, path, token, body).await;
            assert_eq!(
                (refused.status, &refused.body),
                (missing.status, &missing.body),
                "{path}"
            );
        }
    }
    assert_eq!(check(&second.token).await.status, 204);

    let cancelled = call(Method::Delete, &one, Some(&admin), "").await;
    assert_eq!(cancelled.status, 204);
    let refused = check(&second.token).await;
    assert_eq!(refused.status, 410);
    assert!(refused.body.contains("invite_cancelled"));
    let late = join("dan@example.org", Some(second.token)).await;
    assert_eq!(late.status, 410);
    let unknown = check("made up").await;
    assert_eq!(unknown.status, 404);
    assert!(unknown.body.contains("invite_unknown"));
}

async fn call(
    server: &TestServer,
    method: Method,
    path: &str,
    bearer: &str,
    body: Option<String>,
) -> platform::HttpResponse {
    NativeHttp::new()
        .unwrap()
        .send(HttpRequest {
            method,
            url: format!("{}{path}", server.url),
            bearer: Some(bearer.to_owned()),
            json_body: body,
        })
        .await
        .unwrap()
}

#[laravel::test]
async fn tasks_get_server_ids_reach_the_household_and_survive_a_retry(app: Application) {
    use protocol::task::{self, CreateTask, SetTaskDone, Task, TaskSpace, TasksResponse};
    let server = TestServer::start(app).await;
    let ada = login(&server, "ada").await;
    let bob = login(&server, "bob").await;
    let eve = login(&server, "eve").await;
    let body = serde_json::to_string(&household::CreateHouseholdRequest {
        name: "Maple".into(),
    })
    .unwrap();
    let home: Household = serde_json::from_str(
        &post(&server, household::HOUSEHOLDS_PATH, Some(&ada), &body)
            .await
            .body,
    )
    .unwrap();
    let invite: CreatedInvite = serde_json::from_str(
        &post(&server, &household::invites_path(home.id), Some(&ada), "{}")
            .await
            .body,
    )
    .unwrap();
    let accept = serde_json::to_string(&HouseholdInviteRequest {
        token: invite.token,
    })
    .unwrap();
    let joined = post(&server, household::INVITE_ACCEPT_PATH, Some(&bob), &accept).await;
    assert_eq!(joined.status, 200);

    let new = CreateTask {
        key: Uuid::new_v4(),
        space: TaskSpace::Household(home.id),
        title: "Water the plants".into(),
        note: None,
        due: None,
        assignee: None,
        repeat: None,
    };
    let body = serde_json::to_string(&new).unwrap();
    // The reply is lost, so the device sends the same request again.
    let first = post(&server, task::TASKS_PATH, Some(&ada), &body).await;
    let retry = post(&server, task::TASKS_PATH, Some(&ada), &body).await;
    assert_eq!((first.status, retry.status), (200, 200));
    let made: Task = serde_json::from_str(&first.body).unwrap();
    assert_eq!(serde_json::from_str::<Task>(&retry.body).unwrap(), made);

    // Bob finds exactly that one task, and Eve, outside the household, none.
    let bobs: TasksResponse = serde_json::from_str(
        &call(&server, Method::Get, task::TASKS_PATH, &bob, None)
            .await
            .body,
    )
    .unwrap();
    assert_eq!(bobs.tasks, std::slice::from_ref(&made));
    let eves: TasksResponse = serde_json::from_str(
        &call(&server, Method::Get, task::TASKS_PATH, &eve, None)
            .await
            .body,
    )
    .unwrap();
    assert!(eves.tasks.is_empty());

    // Bob ticks it; Ada's list from her last version shows it.
    let tick = serde_json::to_string(&SetTaskDone { done: true }).unwrap();
    let path = task::task_path(made.id);
    let ticked = call(&server, Method::Put, &path, &bob, Some(tick.clone())).await;
    assert_eq!(ticked.status, 200);
    let list = call(
        &server,
        Method::Get,
        &task::tasks_since_path(made.version),
        &ada,
        None,
    )
    .await;
    let list: TasksResponse = serde_json::from_str(&list.body).unwrap();
    assert_eq!(list.tasks.len(), 1);
    assert!(list.tasks[0].done && list.tasks[0].version > made.version);
    assert_eq!(list.head, list.tasks[0].version);

    // Eve cannot tell the task exists.
    assert_eq!(
        call(&server, Method::Put, &path, &eve, Some(tick))
            .await
            .status,
        404
    );
    let theirs = call(&server, Method::Get, task::TASKS_PATH, &eve, None).await;
    assert!(
        serde_json::from_str::<TasksResponse>(&theirs.body)
            .unwrap()
            .tasks
            .is_empty()
    );
    let outside = serde_json::to_string(&CreateTask {
        key: Uuid::new_v4(),
        ..new.clone()
    })
    .unwrap();
    assert_eq!(
        post(&server, task::TASKS_PATH, Some(&eve), &outside)
            .await
            .status,
        404
    );
    // A person who is no member cannot be assigned.
    let bad = serde_json::to_string(&CreateTask {
        key: Uuid::new_v4(),
        assignee: Some(protocol::UserId(9999)),
        ..new
    })
    .unwrap();
    let refused = post(&server, task::TASKS_PATH, Some(&ada), &bad).await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        serde_json::from_str::<protocol::ApiError>(&refused.body)
            .unwrap()
            .code,
        ErrorCode::InvalidAssignee
    );
    assert_eq!(
        post(&server, task::TASKS_PATH, None, &body).await.status,
        401
    );

    // A recurring task: checked, taken back, edited and deleted over HTTP, and
    // each change is announced to the household.
    let routine = serde_json::to_string(&CreateTask {
        key: Uuid::new_v4(),
        repeat: Some(task::NewRepeat {
            kind: task::RepeatKind::Pet,
            every_days: 2,
        }),
        assignee: None,
        due: None,
        ..serde_json::from_str(&body).unwrap()
    })
    .unwrap();
    let made: Task = serde_json::from_str(
        &post(&server, task::TASKS_PATH, Some(&ada), &routine)
            .await
            .body,
    )
    .unwrap();
    let check = serde_json::to_string(&task::CheckTask {
        day: Some("2026-03-02".into()),
    })
    .unwrap();
    let checked = post(&server, &task::check_path(made.id), Some(&bob), &check).await;
    assert_eq!(checked.status, 200);
    let told: Task = serde_json::from_str(&checked.body).unwrap();
    assert_eq!(told.repeat.unwrap().checked.as_deref(), Some("2026-03-02"));
    let edit = serde_json::to_string(&task::UpdateTask {
        title: "Cat".into(),
        note: None,
        repeat: None,
    })
    .unwrap();
    let edit_path = task::edit_path(made.id);
    assert_eq!(
        call(&server, Method::Put, &edit_path, &eve, Some(edit.clone()))
            .await
            .status,
        404
    );
    assert_eq!(
        call(&server, Method::Put, &edit_path, &ada, Some(edit))
            .await
            .status,
        200
    );
    let gone = call(
        &server,
        Method::Delete,
        &task::task_path(made.id),
        &bob,
        None,
    )
    .await;
    assert_eq!(gone.status, 200);
    assert!(serde_json::from_str::<Task>(&gone.body).unwrap().deleted);
    // An interval out of range is refused.
    let bad = serde_json::to_string(&CreateTask {
        key: Uuid::new_v4(),
        repeat: Some(task::NewRepeat {
            kind: task::RepeatKind::Pet,
            every_days: 400,
        }),
        ..serde_json::from_str(&body).unwrap()
    })
    .unwrap();
    assert_eq!(
        post(&server, task::TASKS_PATH, Some(&ada), &bad)
            .await
            .status,
        400
    );
}

#[laravel::test]
async fn contacts_refuse_bad_email_and_hide_from_outsiders(app: Application) {
    use protocol::contact::{
        self, Contact, ContactFields, ContactsResponse, CreateContact, UpdateContact,
    };
    use protocol::task::TaskSpace;
    let server = TestServer::start(app).await;
    let ada = login(&server, "ada").await;
    let bob = login(&server, "bob").await;
    let eve = login(&server, "eve").await;
    let body = serde_json::to_string(&household::CreateHouseholdRequest {
        name: "Maple".into(),
    })
    .unwrap();
    let home: Household = serde_json::from_str(
        &post(&server, household::HOUSEHOLDS_PATH, Some(&ada), &body)
            .await
            .body,
    )
    .unwrap();
    let invite: CreatedInvite = serde_json::from_str(
        &post(&server, &household::invites_path(home.id), Some(&ada), "{}")
            .await
            .body,
    )
    .unwrap();
    let accept = serde_json::to_string(&HouseholdInviteRequest {
        token: invite.token,
    })
    .unwrap();
    assert_eq!(
        post(&server, household::INVITE_ACCEPT_PATH, Some(&bob), &accept)
            .await
            .status,
        200
    );
    let fields = ContactFields {
        name: "Dr. Weiss".into(),
        phone: Some("+49 30 1234".into()),
        ..ContactFields::default()
    };
    let new = CreateContact {
        key: Uuid::new_v4(),
        space: TaskSpace::Household(home.id),
        fields: fields.clone(),
    };
    let body = serde_json::to_string(&new).unwrap();
    // The reply is lost, so the device sends the same request again.
    let first = post(&server, contact::CONTACTS_PATH, Some(&ada), &body).await;
    let retry = post(&server, contact::CONTACTS_PATH, Some(&ada), &body).await;
    assert_eq!((first.status, retry.status), (200, 200));
    let made: Contact = serde_json::from_str(&first.body).unwrap();
    assert_eq!(serde_json::from_str::<Contact>(&retry.body).unwrap(), made);
    // Bob finds exactly that one contact, and Eve, outside the household, none.
    let bobs: ContactsResponse = serde_json::from_str(
        &call(&server, Method::Get, contact::CONTACTS_PATH, &bob, None)
            .await
            .body,
    )
    .unwrap();
    assert_eq!(bobs.contacts, std::slice::from_ref(&made));
    let eves: ContactsResponse = serde_json::from_str(
        &call(&server, Method::Get, contact::CONTACTS_PATH, &eve, None)
            .await
            .body,
    )
    .unwrap();
    assert!(eves.contacts.is_empty());

    // An invalid email is refused with its own code, and changes nothing.
    let path = contact::contact_path(made.id);
    let mut bad = fields.clone();
    bad.email = Some("not-an-email".into());
    let refused = call(
        &server,
        Method::Put,
        &path,
        &bob,
        Some(serde_json::to_string(&UpdateContact { fields: bad }).unwrap()),
    )
    .await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        serde_json::from_str::<protocol::ApiError>(&refused.body)
            .unwrap()
            .code,
        ErrorCode::InvalidContactEmail
    );

    // Bob edits it; Ada's list from her last version shows it.
    let mut good = fields.clone();
    good.email = Some("weiss@praxis.example".into());
    let edit = serde_json::to_string(&UpdateContact { fields: good }).unwrap();
    assert_eq!(
        call(&server, Method::Put, &path, &bob, Some(edit.clone()))
            .await
            .status,
        200
    );
    let list = call(
        &server,
        Method::Get,
        &contact::contacts_since_path(made.version),
        &ada,
        None,
    )
    .await;
    let list: ContactsResponse = serde_json::from_str(&list.body).unwrap();
    assert_eq!(list.contacts.len(), 1);
    assert_eq!(
        list.contacts[0].fields.email.as_deref(),
        Some("weiss@praxis.example")
    );

    // Eve cannot tell the contact exists.
    for method in [Method::Put, Method::Delete] {
        let body = (method == Method::Put).then(|| edit.clone());
        assert_eq!(call(&server, method, &path, &eve, body).await.status, 404);
    }
    let theirs = call(&server, Method::Get, contact::CONTACTS_PATH, &eve, None).await;
    assert!(
        serde_json::from_str::<ContactsResponse>(&theirs.body)
            .unwrap()
            .contacts
            .is_empty()
    );
    let outside = serde_json::to_string(&CreateContact {
        key: Uuid::new_v4(),
        ..new
    })
    .unwrap();
    assert_eq!(
        post(&server, contact::CONTACTS_PATH, Some(&eve), &outside)
            .await
            .status,
        404
    );

    // Deleting leaves an empty record that other devices learn of.
    let deleted = call(&server, Method::Delete, &path, &ada, None).await;
    assert_eq!(deleted.status, 200);
    let list = call(
        &server,
        Method::Get,
        &contact::contacts_since_path(0),
        &bob,
        None,
    )
    .await;
    let list: ContactsResponse = serde_json::from_str(&list.body).unwrap();
    assert_eq!(list.contacts.len(), 1);
    let gone = &list.contacts[0];
    assert!(gone.deleted && gone.fields == ContactFields::default());
    assert_eq!(
        post(&server, contact::CONTACTS_PATH, None, &body)
            .await
            .status,
        401
    );
}

#[laravel::test]
async fn deleting_a_note_leaves_a_record_for_other_devices(app: Application) {
    use protocol::note::{self, CreateNote, Note, NotesResponse, UpdateNote};
    use protocol::task::TaskSpace;
    let server = TestServer::start(app).await;
    let ada = login(&server, "ada").await;

    let new = CreateNote {
        key: Uuid::new_v4(),
        space: TaskSpace::Personal,
        created: 5,
        title: None,
        text: Some("Wi-Fi: kiesel".into()),
    };
    let body = serde_json::to_string(&new).unwrap();
    let made = post(&server, note::NOTES_PATH, Some(&ada), &body).await;
    assert_eq!(made.status, 200);
    let made: Note = serde_json::from_str(&made.body).unwrap();

    // Nothing to save is refused with its own code.
    let empty = serde_json::to_string(&UpdateNote {
        title: Some(" ".into()),
        text: None,
    })
    .unwrap();
    let path = note::note_path(made.id);
    let refused = call(&server, Method::Put, &path, &ada, Some(empty)).await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        serde_json::from_str::<protocol::ApiError>(&refused.body)
            .unwrap()
            .code,
        ErrorCode::NoteEmpty
    );

    let deleted = call(&server, Method::Delete, &path, &ada, None).await;
    assert_eq!(deleted.status, 200);
    let list = call(
        &server,
        Method::Get,
        &note::notes_since_path(made.version),
        &ada,
        None,
    )
    .await;
    let list: NotesResponse = serde_json::from_str(&list.body).unwrap();
    assert_eq!(list.notes.len(), 1);
    let note = &list.notes[0];
    assert!(note.deleted && note.text.is_none() && note.id == made.id);
}
