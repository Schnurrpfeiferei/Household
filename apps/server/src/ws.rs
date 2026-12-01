//! One task per WebSocket connection.

use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::response::Response;
use protocol::{ClientMsg, ErrorCode, MIN_PROTOCOL_VERSION, PROTOCOL_VERSION, ServerMsg, User};
use server_core::{Account, ServiceError, Subscription};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{Instant, timeout};

use crate::AppState;

/// Largest frame accepted. Fits the longest message even if every character
/// needs a JSON escape.
const MAX_FRAME: usize = 64 * 1024;
/// A client that cannot take a frame for this long is disconnected.
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) async fn upgrade(State(state): State<AppState>, ws: WebSocketUpgrade) -> Response {
    // Taken before the upgrade completes, so shutdown cannot miss it.
    let tracked = state.connections.token();
    ws.max_message_size(MAX_FRAME)
        .on_upgrade(move |socket| async move {
            let _tracked = tracked;
            let shutdown = state.shutdown.clone();
            let mut connection = Connection { socket, state };
            let close = tokio::select! {
                closed = connection.run() => closed,
                () = shutdown.cancelled() => {
                    Err(Close(close_code::AWAY, "server shutting down"))
                }
            };
            if let Err(Close(code, reason)) = close {
                let frame = CloseFrame {
                    code,
                    reason: reason.into(),
                };
                let _ = timeout(
                    WRITE_TIMEOUT,
                    connection.socket.send(Message::Close(Some(frame))),
                )
                .await;
            }
        })
}

/// Why the server is ending a connection.
struct Close(u16, &'static str);

/// `Ok` means the peer is already gone.
type Outcome = Result<(), Close>;

const GONE: Close = Close(close_code::NORMAL, "connection lost");

struct Connection {
    socket: WebSocket,
    state: AppState,
}

impl Connection {
    async fn send(&mut self, msg: &ServerMsg) -> Outcome {
        let text =
            serde_json::to_string(msg).map_err(|_| Close(close_code::ERROR, "encoding failed"))?;
        match timeout(WRITE_TIMEOUT, self.socket.send(Message::text(text))).await {
            Ok(Ok(())) => Ok(()),
            _ => Err(GONE),
        }
    }

    async fn refuse(&mut self, code: ErrorCode, reason: &'static str) -> Outcome {
        self.send(&ServerMsg::Error { code, nonce: None }).await?;
        Err(Close(close_code::POLICY, reason))
    }

    /// The next text frame, or `None` once the peer has closed.
    async fn next_text(&mut self) -> Option<String> {
        loop {
            match self.socket.recv().await? {
                Ok(Message::Text(text)) => return Some(text.as_str().to_owned()),
                Ok(Message::Close(_)) | Err(_) => return None,
                // axum answers pings itself; binary frames are unused.
                Ok(_) => {}
            }
        }
    }

    /// Performs the handshake and returns the account and its subscription.
    async fn handshake(&mut self) -> Result<Option<(Account, Subscription)>, Close> {
        let hello = timeout(self.state.config.hello_timeout, self.next_text())
            .await
            .map_err(|_| Close(close_code::POLICY, "no hello"))?;
        let Some(hello) = hello else { return Ok(None) };

        // Check the version before decoding the rest, so that a client whose
        // `Hello` has a different shape still learns that it must update.
        let raw: serde_json::Value = serde_json::from_str(&hello)
            .map_err(|_| Close(close_code::POLICY, "hello is not JSON"))?;
        let version = raw.get("version").and_then(serde_json::Value::as_u64);
        let supported = u64::from(MIN_PROTOCOL_VERSION)..=u64::from(PROTOCOL_VERSION);
        if raw.get("type").and_then(serde_json::Value::as_str) == Some("hello")
            && !version.is_some_and(|v| supported.contains(&v))
        {
            self.refuse(ErrorCode::VersionMismatch, "unsupported protocol version")
                .await?;
        }
        let Ok(ClientMsg::Hello {
            token, resume_from, ..
        }) = serde_json::from_value(raw)
        else {
            self.refuse(ErrorCode::BadRequest, "expected hello").await?;
            return Ok(None);
        };

        let account = match self.state.chat.authenticate_account(&token).await {
            Ok(account) => account,
            Err(ServiceError::Unauthorized) => {
                self.refuse(ErrorCode::Unauthorized, "unauthorized").await?;
                return Ok(None);
            }
            Err(error) => return Err(internal(&error)),
        };
        let subscription = self
            .state
            .chat
            .subscribe(resume_from)
            .await
            .map_err(|e| internal(&e))?;
        Ok(Some((account, subscription)))
    }

    async fn run(&mut self) -> Outcome {
        let Some((Account { user, is_admin }, subscription)) = self.handshake().await? else {
            return Ok(());
        };
        let Subscription {
            head,
            replay,
            mut live,
            tasks: mut task_events,
            contacts: mut contact_events,
            notes: mut note_events,
            entries: mut entry_events,
        } = subscription;

        self.send(&ServerMsg::Ready {
            user: user.clone(),
            seq: head,
            resumed: replay.is_some(),
            is_admin,
        })
        .await?;
        for event in replay.into_iter().flatten() {
            self.send(&ServerMsg::MessageCreated {
                seq: event.seq,
                msg: event.msg,
            })
            .await?;
        }

        let idle = self.state.config.idle_timeout;
        let mut deadline = Instant::now() + idle;
        loop {
            // Both branches that read are cancel safe.
            tokio::select! {
                event = live.recv() => match event {
                    Ok(event) => {
                        let msg = ServerMsg::MessageCreated {
                            seq: event.seq,
                            msg: event.msg.clone(),
                        };
                        self.send(&msg).await?;
                    }
                    // Skipping events would corrupt the client's history.
                    // Disconnecting makes it resume from where it is.
                    Err(RecvError::Lagged(_)) => {
                        return Err(Close(close_code::AGAIN, "too slow, reconnect"));
                    }
                    Err(RecvError::Closed) => {
                        return Err(Close(close_code::AWAY, "server shutting down"));
                    }
                },
                event = task_events.recv() => match event {
                    Ok(event) if event.audience.contains(&user.id) => {
                        self.send(&ServerMsg::TaskChanged { task: event.task.clone() }).await?;
                    }
                    Ok(_) => {}
                    // The client asks for what it missed after it reconnects.
                    Err(RecvError::Lagged(_)) => {
                        return Err(Close(close_code::AGAIN, "too slow, reconnect"));
                    }
                    Err(RecvError::Closed) => {
                        return Err(Close(close_code::AWAY, "server shutting down"));
                    }
                },
                event = contact_events.recv() => match event {
                    Ok(event) if event.audience.contains(&user.id) => {
                        self.send(&ServerMsg::ContactChanged { contact: event.contact.clone() }).await?;
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => {
                        return Err(Close(close_code::AGAIN, "too slow, reconnect"));
                    }
                    Err(RecvError::Closed) => {
                        return Err(Close(close_code::AWAY, "server shutting down"));
                    }
                },
                event = note_events.recv() => match event {
                    Ok(event) if event.audience.contains(&user.id) => {
                        self.send(&ServerMsg::NoteChanged { note: event.note.clone() }).await?;
                    }
                    Ok(_) => {}
                    // The client asks for what it missed after it reconnects.
                    Err(RecvError::Lagged(_)) => {
                        return Err(Close(close_code::AGAIN, "too slow, reconnect"));
                    }
                    Err(RecvError::Closed) => {
                        return Err(Close(close_code::AWAY, "server shutting down"));
                    }
                },
                event = entry_events.recv() => match event {
                    Ok(event) if event.audience.contains(&user.id) => {
                        self.send(&ServerMsg::EntryChanged { entry: event.entry.clone() }).await?;
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => {
                        return Err(Close(close_code::AGAIN, "too slow, reconnect"));
                    }
                    Err(RecvError::Closed) => {
                        return Err(Close(close_code::AWAY, "server shutting down"));
                    }
                },
                text = self.next_text() => {
                    let Some(text) = text else { return Ok(()) };
                    deadline = Instant::now() + idle;
                    self.handle(&user, &text).await?;
                }
                () = tokio::time::sleep_until(deadline) => {
                    return Err(Close(close_code::AWAY, "idle"));
                }
            }
        }
    }

    async fn handle(&mut self, user: &User, text: &str) -> Outcome {
        match serde_json::from_str(text) {
            Ok(ClientMsg::Send {
                channel,
                text,
                nonce,
            }) => {
                let reply = match self
                    .state
                    .chat
                    .send(user.clone(), channel, text, nonce)
                    .await
                {
                    Ok(seq) => ServerMsg::Ack { nonce, seq },
                    Err(error) => {
                        if error.code() == ErrorCode::Internal {
                            tracing::error!(%error, "send failed");
                        }
                        ServerMsg::Error {
                            code: error.code(),
                            nonce: Some(nonce),
                        }
                    }
                };
                self.send(&reply).await
            }
            Ok(ClientMsg::Ping) => self.send(&ServerMsg::Pong).await,
            Ok(ClientMsg::Hello { .. }) | Err(_) => {
                self.send(&ServerMsg::Error {
                    code: ErrorCode::BadRequest,
                    nonce: None,
                })
                .await
            }
        }
    }
}

fn internal(error: &ServiceError) -> Close {
    tracing::error!(%error, "handshake failed");
    Close(close_code::ERROR, "internal error")
}
