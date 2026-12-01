//! Pins the JSON wire format, which old clients depend on.

use protocol::{ChannelId, ClientMsg, ErrorCode, ServerMsg, Uuid};
use serde_json::json;

#[test]
fn hello_shape() {
    let msg = ClientMsg::Hello {
        token: "t".into(),
        version: 1,
        resume_from: Some(7),
    };
    assert_eq!(
        serde_json::to_value(&msg).unwrap(),
        json!({"type": "hello", "token": "t", "version": 1, "resume_from": 7})
    );
}

#[test]
fn send_round_trip() {
    let msg = ClientMsg::Send {
        channel: ChannelId(3),
        text: "hi".into(),
        nonce: Uuid::from_u128(1),
    };
    let text = serde_json::to_string(&msg).unwrap();
    assert_eq!(serde_json::from_str::<ClientMsg>(&text).unwrap(), msg);
}

#[test]
fn unknown_error_code_still_decodes() {
    let msg: ServerMsg =
        serde_json::from_value(json!({"type": "error", "code": "from_the_future", "nonce": null}))
            .unwrap();
    assert_eq!(
        msg,
        ServerMsg::Error {
            code: ErrorCode::Unknown,
            nonce: None
        }
    );
}

#[test]
fn sign_in_shapes() {
    use protocol::rest::{LoginRequest, RegistrationMode, ServerSettings};
    let request = LoginRequest {
        email: "a@b.c".into(),
        password: "pw".into(),
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"email": "a@b.c", "password": "pw"})
    );
    assert_eq!(
        serde_json::to_value(ServerSettings {
            registration: RegistrationMode::Invite
        })
        .unwrap(),
        json!({"registration": "invite"})
    );
}

#[test]
fn ready_says_whether_the_account_is_the_admin() {
    let user = json!({"id": 1, "name": "ada"});
    let frame = json!({"type": "ready", "user": user, "seq": 3, "resumed": true, "is_admin": true});
    let msg: ServerMsg = serde_json::from_value(frame.clone()).unwrap();
    assert!(matches!(msg, ServerMsg::Ready { is_admin: true, .. }));
    assert_eq!(serde_json::to_value(&msg).unwrap(), frame);

    // A server that does not say grants nothing.
    let older = json!({"type": "ready", "user": user, "seq": 3, "resumed": true});
    let msg: ServerMsg = serde_json::from_value(older).unwrap();
    assert!(matches!(
        msg,
        ServerMsg::Ready {
            is_admin: false,
            ..
        }
    ));
}
