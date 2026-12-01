//! Realtime messages, encoded as JSON text frames.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::contact::Contact;
use crate::note::Note;
use crate::calendar::CalendarEntry;
use crate::task::Task;
use crate::{ChannelId, ErrorCode, Message, User};

/// Path of the WebSocket endpoint.
pub const PATH: &str = "/ws";

/// Messages from client to server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Must be the first frame on a connection.
    Hello {
        token: String,
        version: u32,
        /// Highest event sequence number the client has applied. `None` asks
        /// for a fresh session.
        resume_from: Option<u64>,
    },
    Send {
        channel: ChannelId,
        text: String,
        /// Idempotency key: resending the same nonce never creates a second
        /// message.
        nonce: Uuid,
    },
    Ping,
}

/// Messages from server to client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// Reply to a successful `Hello`.
    Ready {
        user: User,
        /// Newest sequence number at the time of the handshake.
        seq: u64,
        /// `true`: every event after `resume_from` follows. `false`: the
        /// client must discard cached history and fetch it again over REST.
        resumed: bool,
        /// Whether this account is the server's admin. Shells may use it to
        /// show admin pages, never to grant anything.
        #[serde(default)]
        is_admin: bool,
    },
    MessageCreated {
        seq: u64,
        msg: Message,
    },
    /// The server has stored the message with this nonce.
    Ack {
        nonce: Uuid,
        seq: u64,
    },
    Error {
        code: ErrorCode,
        /// Set when the error answers a specific `Send`.
        nonce: Option<Uuid>,
    },
    /// A task changed. Sent to everyone who can see it, including the client
    /// whose change it was.
    TaskChanged {
        task: Task,
    },
    /// A contact changed, or was deleted. Sent like [`ServerMsg::TaskChanged`].
    ContactChanged {
        contact: Contact,
    },
    /// A note changed, or was deleted. Sent like [`ServerMsg::TaskChanged`].
    NoteChanged {
        note: Note,
    },
    /// A calendar entry changed or was deleted. Sent like [`ServerMsg::TaskChanged`].
    EntryChanged {
        entry: CalendarEntry,
    },
    Pong,
}
