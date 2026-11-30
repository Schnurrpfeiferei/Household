//! The real server and real cores over loopback.

mod support;

use app_core::{ConnectionState, DeliveryStatus, Event};
use futures::{SinkExt, StreamExt};
use platform::{Http, HttpRequest, Method};
use platform_native::NativeHttp;
use protocol::rest::{LoginRequest, LoginResponse};
use protocol::{ChannelId, ClientMsg, ErrorCode, PROTOCOL_VERSION, ServerMsg, Uuid};
use server_core::ServiceConfig;
use support::{Client, PATIENCE, TestServer, client_config};
use tokio::net::TcpStream;
use tokio::time::{Duration, sleep, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

const GENERAL: ChannelId = ChannelId(1);

/// Polls until `done` holds.
async fn eventually(what: &str, done: impl Fn() -> bool) {
    timeout(PATIENCE, async {
        while !done() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting to {what}"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_from_a_reaches_b_with_the_right_sequence_number() {
    let server = TestServer::start().await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;

    ada.send("hello bob");
    let seen = bob.wait_for_messages(&[("hello bob", 1)]).await;
    assert_eq!(seen.messages[0].author, "ada");
    assert!(!seen.messages[0].mine);
    let own = ada.wait_for_messages(&[("hello bob", 1)]).await;
    assert!(own.messages[0].mine);
    assert_eq!(own.messages[0].status, DeliveryStatus::Sent);
    assert_eq!(own.messages[0].key, seen.messages[0].key);

    bob.send("hi ada");
    let expected = [("hello bob", 1), ("hi ada", 2)];
    ada.wait_for_messages(&expected).await;
    bob.wait_for_messages(&expected).await;

    // A latecomer reads the same sequence over REST.
    let mut carol = Client::sign_in(&server, "carol").await;
    carol.wait_for_messages(&expected).await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn reconnect_resumes_with_only_the_missed_messages() {
    let server = TestServer::start().await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;
    ada.send("one");
    bob.wait_for_messages(&[("one", 1)]).await;

    bob.network.go_offline();
    bob.wait("notice the drop", |vm| {
        matches!(vm.connection, ConnectionState::Reconnecting { .. })
    })
    .await;
    ada.send("two");
    ada.send("three");
    ada.wait("confirm both", |vm| {
        vm.messages.len() == 3 && vm.messages.iter().all(|m| m.seq.is_some())
    })
    .await;
    assert_eq!(bob.app.view().messages.len(), 1);

    let before = bob.network.received().len();
    bob.network.go_online();
    let view = bob
        .wait("catch up", |vm| {
            vm.connection == ConnectionState::Online && vm.messages.len() == 3
        })
        .await;
    let seqs: Vec<_> = view.messages.iter().map(|m| m.seq.unwrap()).collect();
    assert_eq!(seqs, [1, 2, 3]);

    let last_hello = bob
        .network
        .sent()
        .into_iter()
        .rev()
        .find(|m| matches!(m, ClientMsg::Hello { .. }))
        .unwrap();
    assert!(matches!(
        last_hello,
        ClientMsg::Hello {
            resume_from: Some(1),
            ..
        }
    ));
    let after = bob.network.received().split_off(before);
    assert!(matches!(
        after[0],
        ServerMsg::Ready {
            resumed: true,
            seq: 3,
            ..
        }
    ));
    // Only what was missed: the first message was not sent again.
    let replayed: Vec<_> = after
        .iter()
        .filter_map(|m| match m {
            ServerMsg::MessageCreated { seq, .. } => Some(*seq),
            _ => None,
        })
        .collect();
    assert_eq!(replayed, [2, 3]);
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_too_far_behind_resyncs_over_rest() {
    let server = TestServer::with(ServiceConfig {
        replay_limit: 2,
        ..ServiceConfig::default()
    })
    .await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;
    ada.send("1");
    bob.wait_for_messages(&[("1", 1)]).await;

    bob.network.go_offline();
    for text in ["2", "3", "4", "5"] {
        ada.send(text);
    }
    ada.wait("confirm", |vm| {
        vm.messages.len() == 5 && vm.messages.iter().all(|m| m.seq.is_some())
    })
    .await;

    bob.network.go_online();
    bob.wait_for_messages(&[("1", 1), ("2", 2), ("3", 3), ("4", 4), ("5", 5)])
        .await;
    assert!(bob.network.received().iter().any(|m| matches!(
        m,
        ServerMsg::Ready {
            resumed: false,
            seq: 5,
            ..
        }
    )));
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_retry_after_a_lost_ack_creates_no_duplicate() {
    let server = TestServer::start().await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;

    // The server stores the message, but Ada hears nothing back.
    ada.network.set_deaf(true);
    ada.send("once");
    bob.wait_for_messages(&[("once", 1)]).await;
    // Both replies must have been lost before Ada can hear again.
    eventually("lose the ack and the echo", || {
        let lost = ada.network.lost();
        lost.iter().any(|m| matches!(m, ServerMsg::Ack { .. }))
            && lost
                .iter()
                .any(|m| matches!(m, ServerMsg::MessageCreated { .. }))
    })
    .await;
    assert_eq!(ada.app.view().messages[0].status, DeliveryStatus::Sending);

    ada.network.set_deaf(false);
    ada.network.cut();
    ada.wait_for_messages(&[("once", 1)]).await;

    // Ada did send it twice, with one nonce.
    let nonces = || -> Vec<Uuid> {
        ada.network
            .sent()
            .iter()
            .filter_map(|m| match m {
                ClientMsg::Send { nonce, .. } => Some(*nonce),
                _ => None,
            })
            .collect()
    };
    eventually("acknowledge the retry with the original number", || {
        ada.network
            .received()
            .iter()
            .any(|m| matches!(m, ServerMsg::Ack { seq: 1, .. }))
    })
    .await;
    let sent = nonces();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], sent[1]);

    // The next number is 2, so the retry consumed none.
    bob.send("next");
    let expected = [("once", 1), ("next", 2)];
    ada.wait_for_messages(&expected).await;
    bob.wait_for_messages(&expected).await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_written_offline_arrives_after_reconnecting() {
    let server = TestServer::start().await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;
    ada.network.go_offline();
    ada.wait("notice the drop", |vm| {
        vm.connection != ConnectionState::Online
    })
    .await;
    ada.send("from the tunnel");
    ada.network.go_online();
    bob.wait_for_messages(&[("from the tunnel", 1)]).await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn background_and_foreground_resume() {
    let server = TestServer::start().await;
    let mut ada = Client::sign_in(&server, "ada").await;
    let mut bob = Client::sign_in(&server, "bob").await;
    bob.app.dispatch(Event::Background);
    bob.wait("go offline", |vm| vm.connection == ConnectionState::Offline)
        .await;
    ada.send("while you were away");
    ada.wait_for_messages(&[("while you were away", 1)]).await;
    bob.app.dispatch(Event::Foreground);
    bob.wait_for_messages(&[("while you were away", 1)]).await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_outdated_core_is_told_to_update() {
    let server = TestServer::start().await;
    let mut config = client_config(&server);
    config.protocol_version = PROTOCOL_VERSION + 1;
    let mut old = Client::new(config);
    old.app.dispatch(Event::Login {
        username: "ada".into(),
    });
    old.wait("require an update", |vm| {
        vm.connection == ConnectionState::UpdateRequired
    })
    .await;

    // Several backoff periods later it has not tried again.
    sleep(Duration::from_millis(500)).await;
    assert_eq!(old.network.sent().len(), 1);
    assert_eq!(old.app.view().connection, ConnectionState::UpdateRequired);
    server.stop().await;
}

type Raw = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn open(server: &TestServer) -> Raw {
    tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .unwrap()
        .0
}

async fn write(socket: &mut Raw, text: String) {
    socket.send(Message::text(text)).await.unwrap();
}

async fn next(socket: &mut Raw) -> Message {
    timeout(PATIENCE, socket.next())
        .await
        .expect("a frame in time")
        .expect("an open stream")
        .unwrap()
}

async fn read(socket: &mut Raw) -> ServerMsg {
    let message = next(socket).await;
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn close_code(socket: &mut Raw) -> CloseCode {
    match next(socket).await {
        Message::Close(Some(frame)) => frame.code,
        other => panic!("expected a close frame, got {other:?}"),
    }
}

async fn login(server: &TestServer, name: &str) -> String {
    let response = NativeHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: Method::Post,
            url: format!("{}/api/login", server.url),
            bearer: None,
            json_body: Some(
                serde_json::to_string(&LoginRequest {
                    username: name.into(),
                })
                .unwrap(),
            ),
        })
        .await
        .unwrap();
    assert_eq!(response.status, 200);
    serde_json::from_str::<LoginResponse>(&response.body)
        .unwrap()
        .token
}

fn hello(token: &str, version: u32) -> String {
    serde_json::to_string(&ClientMsg::Hello {
        token: token.into(),
        version,
        resume_from: None,
    })
    .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_handshake_rejects_other_versions_and_bad_tokens() {
    let server = TestServer::start().await;
    let token = login(&server, "ada").await;
    let refused = [
        (
            hello(&token, PROTOCOL_VERSION + 1),
            ErrorCode::VersionMismatch,
        ),
        (hello(&token, 0), ErrorCode::VersionMismatch),
        // A future `Hello` with a different shape.
        (
            r#"{"type":"hello","version":99,"credentials":{}}"#.to_owned(),
            ErrorCode::VersionMismatch,
        ),
        (hello("forged", PROTOCOL_VERSION), ErrorCode::Unauthorized),
        (r#"{"type":"ping"}"#.to_owned(), ErrorCode::BadRequest),
    ];
    for (frame, expected) in refused {
        let mut socket = open(&server).await;
        write(&mut socket, frame).await;
        assert_eq!(
            read(&mut socket).await,
            ServerMsg::Error {
                code: expected,
                nonce: None
            }
        );
        assert_eq!(close_code(&mut socket).await, CloseCode::Policy);
    }
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repeated_nonce_is_acked_but_broadcast_once() {
    let server = TestServer::start().await;
    let token = login(&server, "ada").await;
    let mut socket = open(&server).await;
    write(&mut socket, hello(&token, PROTOCOL_VERSION)).await;
    assert!(matches!(read(&mut socket).await, ServerMsg::Ready { .. }));

    let nonce = Uuid::new_v4();
    let send = serde_json::to_string(&ClientMsg::Send {
        channel: GENERAL,
        text: "twice".into(),
        nonce,
    })
    .unwrap();
    write(&mut socket, send.clone()).await;
    write(&mut socket, send).await;
    write(&mut socket, r#"{"type":"ping"}"#.to_owned()).await;

    let mut acks = Vec::new();
    let mut created = 0;
    // The broadcast and the replies may interleave in any order.
    let mut pong = false;
    while !(pong && created == 1) {
        match read(&mut socket).await {
            ServerMsg::Ack { nonce: n, seq } => acks.push((n, seq)),
            ServerMsg::MessageCreated { seq, msg } => {
                assert_eq!((seq, msg.nonce), (1, nonce));
                created += 1;
            }
            ServerMsg::Pong => pong = true,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(acks, [(nonce, 1), (nonce, 1)]);
    let extra = timeout(Duration::from_millis(200), socket.next()).await;
    assert!(extra.is_err(), "no second broadcast: {extra:?}");
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn shutdown_closes_websockets_with_going_away() {
    let server = TestServer::start().await;
    let token = login(&server, "ada").await;
    let mut socket = open(&server).await;
    write(&mut socket, hello(&token, PROTOCOL_VERSION)).await;
    assert!(matches!(read(&mut socket).await, ServerMsg::Ready { .. }));

    let stopping = tokio::spawn(server.stop());
    assert_eq!(close_code(&mut socket).await, CloseCode::Away);
    // Completes the closing handshake so the server can finish draining.
    while socket.next().await.is_some() {}
    stopping.await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn rest_requires_a_session_and_reports_health() {
    let server = TestServer::start().await;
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
    server.stop().await;
}
