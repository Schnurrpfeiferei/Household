//! The single task that owns all state. Everything that happens, whether user
//! input or finished I/O, arrives as a [`Msg`] and is handled in order, so
//! there are no locks around the state and no races between handlers.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::StreamExt;
use platform::{
    Http, HttpRequest, Method, Result as PlatformResult, SocketConnection, SocketEvent,
    UnboundedReceiver, UnboundedSender,
};
use protocol::rest::{self, ChannelsResponse, HistoryResponse, LoginRequest, LoginResponse};
use protocol::{ApiError, ChannelId, ClientMsg, ErrorCode, MAX_MESSAGE_CHARS, ServerMsg, Uuid, ws};
use serde::de::DeserializeOwned;

use crate::state::{Chat, Delivery, History, MAX_WINDOW, Pending};
use crate::view::{Appearance, ConnectionState, Destination, ViewModel};
use crate::{Config, Deps, Event, Observer, backoff};

const TOKEN_KEY: &str = "session_token";
const USERNAME_KEY: &str = "last_username";
const CHANNEL_KEY: &str = "selected_channel";
const APPEARANCE_KEY: &str = "appearance";

/// A failed REST call.
pub(crate) enum Failure {
    Unauthorized,
    Other(String),
}

pub(crate) enum Msg {
    Event(Event),
    Subscribe(Arc<dyn Observer>),
    Shutdown,
    Tick,
    LoggedIn {
        session: u64,
        result: Result<LoginResponse, Failure>,
    },
    Connected {
        generation: u64,
        result: PlatformResult<SocketConnection>,
    },
    Socket {
        generation: u64,
        event: SocketEvent,
    },
    Channels {
        session: u64,
        result: Result<ChannelsResponse, Failure>,
    },
    History {
        session: u64,
        epoch: u64,
        channel: ChannelId,
        older: bool,
        result: Result<HistoryResponse, Failure>,
    },
}

pub(crate) struct Actor {
    deps: Deps,
    config: Config,
    tx: UnboundedSender<Msg>,

    view_slot: Arc<Mutex<ViewModel>>,
    published: ViewModel,
    observers: Vec<Arc<dyn Observer>>,

    chat: Chat,
    token: Option<String>,
    status: ConnectionState,
    error: Option<String>,
    last_username: String,
    preferred_channel: Option<ChannelId>,
    draft_revision: u64,
    destination: Destination,
    appearance: Appearance,
    loading_channels: bool,
    background: bool,

    /// Bumped on every sign-in and sign-out; stale REST replies are dropped.
    session: u64,
    /// Bumped on every connection attempt; stale socket messages are dropped.
    generation: u64,
    socket: Option<UnboundedSender<String>>,
    /// The handshake on the current socket has completed.
    ready: bool,
    attempt: u32,
    last_rx_ms: u64,
}

impl Actor {
    pub fn new(
        deps: Deps,
        config: Config,
        tx: UnboundedSender<Msg>,
        view_slot: Arc<Mutex<ViewModel>>,
    ) -> Self {
        Self {
            deps,
            config,
            tx,
            view_slot,
            published: ViewModel::default(),
            observers: Vec::new(),
            chat: Chat::default(),
            token: None,
            status: ConnectionState::LoggedOut,
            error: None,
            last_username: String::new(),
            preferred_channel: None,
            draft_revision: 0,
            destination: Destination::default(),
            appearance: Appearance::default(),
            loading_channels: false,
            background: false,
            session: 0,
            generation: 0,
            socket: None,
            ready: false,
            attempt: 0,
            last_rx_ms: 0,
        }
    }

    pub async fn run(mut self, mut rx: UnboundedReceiver<Msg>) {
        self.start_ticker();
        while let Some(msg) = rx.next().await {
            match msg {
                Msg::Shutdown => break,
                Msg::Subscribe(observer) => {
                    observer.changed(self.published.clone());
                    self.observers.push(observer);
                }
                msg => self.handle(msg).await,
            }
            self.publish();
        }
    }

    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Event(event) => self.event(event).await,
            Msg::Tick => self.tick(),
            Msg::LoggedIn { session, result } if session == self.session => {
                self.logged_in(result).await;
            }
            Msg::Connected { generation, result } if generation == self.generation => {
                self.connected(result);
            }
            Msg::Socket { generation, event } if generation == self.generation => match event {
                SocketEvent::Text(text) => self.frame(&text).await,
                SocketEvent::Closed(reason) => {
                    tracing::debug!(?reason, "socket closed");
                    self.connection_lost();
                }
            },
            Msg::Channels { session, result } if session == self.session => {
                self.channels_loaded(result).await;
            }
            Msg::History {
                session,
                epoch,
                channel,
                older,
                result,
            } if session == self.session && epoch == self.chat.epoch => {
                self.history_loaded(channel, older, result).await;
            }
            // Replies that belong to an abandoned session or connection.
            _ => {}
        }
    }

    fn publish(&mut self) {
        let mut vm = ViewModel {
            connection: self.status.clone(),
            destination: self.destination,
            appearance: self.appearance,
            last_username: self.last_username.clone(),
            draft_revision: self.draft_revision,
            error: self.error.clone(),
            ..ViewModel::default()
        };
        self.chat.render(self.config.page_size, &mut vm);
        if vm == self.published {
            return;
        }
        self.published = vm.clone();
        *self
            .view_slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = vm.clone();
        for observer in &self.observers {
            observer.changed(vm.clone());
        }
    }

    // ---- events from the shell ------------------------------------------

    async fn event(&mut self, event: Event) {
        match event {
            Event::Init => self.init().await,
            Event::Login { username } => self.login(username),
            Event::Logout => self.sign_out(None).await,
            Event::SelectChannel { channel } => self.select(channel).await,
            Event::SetDraft { text } => {
                if let Some(channel) = self.chat.selected {
                    self.chat.log(channel).draft = text;
                }
            }
            Event::SendMessage { channel, text } => self.send_message(channel, &text),
            Event::RetryMessage { nonce } => self.retry(nonce),
            Event::DiscardMessage { nonce } => {
                self.chat
                    .outbox
                    .retain(|p| p.nonce != nonce || p.delivery != Delivery::Failed);
            }
            Event::LoadOlder => self.load_older(),
            Event::SetWindow { skip_newest, limit } => {
                if let Some(channel) = self.chat.selected {
                    let log = self.chat.log(channel);
                    log.skip_newest = skip_newest;
                    log.limit = limit.clamp(1, MAX_WINDOW);
                    self.fill_window(channel);
                }
            }
            Event::Foreground => {
                self.background = false;
                if self.may_connect() {
                    self.attempt = 0;
                    self.status = ConnectionState::Connecting;
                    self.connect(Duration::ZERO);
                }
            }
            Event::Background => {
                self.background = true;
                if self.may_connect() {
                    self.drop_connection();
                    self.status = ConnectionState::Offline;
                }
            }
            Event::DismissError => self.error = None,
            Event::Navigate { to } => self.destination = to,
            Event::SetAppearance { appearance } => self.set_appearance(appearance).await,
        }
    }

    async fn init(&mut self) {
        if self.token.is_some() || self.status != ConnectionState::LoggedOut {
            return;
        }
        if let Ok(Some(saved)) = self.deps.storage.get(APPEARANCE_KEY).await {
            // An unknown value, perhaps from a newer build, follows the device.
            self.appearance = Appearance::from_saved(&saved).unwrap_or_default();
        }
        if let Ok(Some(name)) = self.deps.storage.get(USERNAME_KEY).await {
            self.last_username = name;
        }
        if let Ok(Some(id)) = self.deps.storage.get(CHANNEL_KEY).await {
            self.preferred_channel = id.parse().ok().map(ChannelId);
        }
        match self.deps.keychain.get(TOKEN_KEY).await {
            Ok(Some(token)) => self.start_session(token),
            Ok(None) => {}
            Err(e) => self.error = Some(format!("Could not read the saved session: {e}")),
        }
    }

    async fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
        let saved = appearance.saved();
        if let Err(e) = self.deps.storage.set(APPEARANCE_KEY, saved).await {
            tracing::warn!(error = %e, "could not save the appearance");
        }
    }

    fn login(&mut self, username: String) {
        let username = username.trim().to_owned();
        if self.token.is_some() || self.status == ConnectionState::SigningIn || username.is_empty()
        {
            return;
        }
        self.session += 1;
        self.status = ConnectionState::SigningIn;
        self.error = None;
        self.last_username = username.clone();

        let session = self.session;
        let request = serde_json::to_string(&LoginRequest { username })
            .map(|body| HttpRequest {
                method: Method::Post,
                url: self.url(rest::LOGIN_PATH),
                bearer: None,
                json_body: Some(body),
            })
            .map_err(|e| Failure::Other(e.to_string()));
        self.call(request, move |result| Msg::LoggedIn { session, result });
    }

    async fn logged_in(&mut self, result: Result<LoginResponse, Failure>) {
        match result {
            Ok(response) => {
                // A failed write only means signing in again next launch.
                if let Err(e) = self.deps.keychain.set(TOKEN_KEY, &response.token).await {
                    tracing::warn!(error = %e, "could not save the session");
                }
                let name = &response.user.name;
                self.last_username = name.clone();
                if let Err(e) = self.deps.storage.set(USERNAME_KEY, name).await {
                    tracing::warn!(error = %e, "could not save the user name");
                }
                self.chat.me = Some(response.user);
                self.start_session(response.token);
            }
            Err(failure) => {
                self.status = ConnectionState::LoggedOut;
                self.error = Some(match failure {
                    Failure::Unauthorized => "Sign-in was refused.".to_owned(),
                    Failure::Other(reason) => format!("Sign-in failed: {reason}"),
                });
            }
        }
    }

    fn start_session(&mut self, token: String) {
        self.token = Some(token);
        self.attempt = 0;
        if self.background {
            self.status = ConnectionState::Offline;
        } else {
            self.status = ConnectionState::Connecting;
            self.connect(Duration::ZERO);
        }
    }

    async fn sign_out(&mut self, error: Option<String>) {
        self.session += 1;
        self.drop_connection();
        self.token = None;
        // Keep counting epochs so no old history reply can ever match.
        let epoch = self.chat.epoch + 1;
        self.chat = Chat {
            epoch,
            ..Chat::default()
        };
        self.loading_channels = false;
        self.draft_revision += 1;
        self.destination = Destination::default();
        self.status = ConnectionState::LoggedOut;
        self.error = error;
        if let Err(e) = self.deps.keychain.remove(TOKEN_KEY).await {
            tracing::warn!(error = %e, "could not forget the session");
        }
    }

    async fn select(&mut self, channel: ChannelId) {
        if self.token.is_none() || self.chat.selected == Some(channel) {
            return;
        }
        self.chat.selected = Some(channel);
        self.preferred_channel = Some(channel);
        let log = self.chat.log(channel);
        log.unread = 0;
        log.skip_newest = 0;
        self.draft_revision += 1;
        self.ensure_data();
        let id = channel.to_string();
        if let Err(e) = self.deps.storage.set(CHANNEL_KEY, &id).await {
            tracing::warn!(error = %e, "could not save the selected channel");
        }
    }

    fn send_message(&mut self, channel: ChannelId, text: &str) {
        let text = text.trim();
        if self.token.is_none() || text.is_empty() {
            return;
        }
        if text.chars().count() > MAX_MESSAGE_CHARS {
            self.error = Some(format!(
                "Messages are limited to {MAX_MESSAGE_CHARS} characters."
            ));
            return;
        }
        let nonce = Uuid::new_v4();
        self.chat.outbox.push(Pending {
            nonce,
            channel,
            text: text.to_owned(),
            created_ms: self.deps.clock.now_ms(),
            delivery: Delivery::Queued,
        });
        let log = self.chat.log(channel);
        log.draft.clear();
        log.skip_newest = 0;
        self.draft_revision += 1;
        self.transmit(nonce);
    }

    fn retry(&mut self, nonce: Uuid) {
        let failed = self
            .chat
            .outbox
            .iter_mut()
            .find(|p| p.nonce == nonce && p.delivery == Delivery::Failed);
        if let Some(pending) = failed {
            pending.delivery = Delivery::Queued;
            self.transmit(nonce);
        }
    }

    /// Sends a queued message if the connection is usable. Otherwise the next
    /// `Ready` sends it.
    fn transmit(&self, nonce: Uuid) {
        if !self.ready {
            return;
        }
        if let Some(p) = self.chat.outbox.iter().find(|p| p.nonce == nonce) {
            self.send_frame(&ClientMsg::Send {
                channel: p.channel,
                text: p.text.clone(),
                nonce,
            });
        }
    }

    fn load_older(&mut self) {
        let Some(channel) = self.chat.selected else {
            return;
        };
        let page = self.config.page_size;
        let log = self.chat.log(channel);
        let limit = if log.limit == 0 { page } else { log.limit };
        if limit < MAX_WINDOW {
            log.limit = limit.saturating_add(page).min(MAX_WINDOW);
        } else {
            // The window is full: slide it back instead of growing it.
            let oldest_useful = log.messages.len() as u32;
            log.skip_newest = log.skip_newest.saturating_add(page).min(oldest_useful);
        }
        self.fill_window(channel);
    }

    // ---- REST -------------------------------------------------------------

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.config.server_url.trim_end_matches('/'))
    }

    /// Runs a request in the background and reports the decoded reply.
    fn call<T, F>(&self, request: Result<HttpRequest, Failure>, reply: F)
    where
        T: DeserializeOwned + 'static,
        F: FnOnce(Result<T, Failure>) -> Msg + platform::MaybeSend + 'static,
    {
        let http = self.deps.http.clone();
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            let result = match request {
                Ok(request) => fetch(http, request).await,
                Err(failure) => Err(failure),
            };
            let _ = tx.unbounded_send(reply(result));
        }));
    }

    fn get(&self, path: &str) -> Result<HttpRequest, Failure> {
        Ok(HttpRequest {
            method: Method::Get,
            url: self.url(path),
            bearer: self.token.clone(),
            json_body: None,
        })
    }

    /// Fetches whatever the screen needs and does not have yet.
    fn ensure_data(&mut self) {
        if !self.ready {
            return;
        }
        if self.chat.channels.is_empty() && !self.loading_channels {
            self.loading_channels = true;
            let session = self.session;
            let request = self.get(rest::CHANNELS_PATH);
            self.call(request, move |result| Msg::Channels { session, result });
        }
        if let Some(channel) = self.chat.selected
            && self.chat.log(channel).history == History::NotLoaded
        {
            self.chat.log(channel).history = History::Loading;
            self.fetch_history(channel, None);
        }
    }

    /// Fetches an older page if the window reaches past the cache.
    fn fill_window(&mut self, channel: ChannelId) {
        let page = self.config.page_size;
        let ready = self.ready;
        let log = self.chat.log(channel);
        let limit = if log.limit == 0 { page } else { log.limit };
        let wanted = log.skip_newest.saturating_add(limit) as usize;
        if !ready
            || log.history != History::Loaded
            || !log.has_older
            || log.loading_older
            || log.messages.len() >= wanted
        {
            return;
        }
        let before = log.messages.keys().next().copied();
        log.loading_older = true;
        self.fetch_history(channel, before);
    }

    fn fetch_history(&self, channel: ChannelId, before: Option<u64>) {
        let session = self.session;
        let epoch = self.chat.epoch;
        let older = before.is_some();
        let path = rest::history_path(channel, before, self.config.page_size);
        self.call(self.get(&path), move |result| Msg::History {
            session,
            epoch,
            channel,
            older,
            result,
        });
    }

    async fn channels_loaded(&mut self, result: Result<ChannelsResponse, Failure>) {
        self.loading_channels = false;
        match result {
            Ok(response) => {
                self.chat.channels = response.channels;
                let exists = |id: &ChannelId| self.chat.channels.iter().any(|c| c.id == *id);
                if !self.chat.selected.as_ref().is_some_and(exists) {
                    let selected = self
                        .preferred_channel
                        .filter(exists)
                        .or_else(|| self.chat.channels.first().map(|c| c.id));
                    self.chat.selected = selected;
                    self.draft_revision += 1;
                }
                self.ensure_data();
            }
            Err(failure) => self.rest_failed("Could not load channels", failure).await,
        }
    }

    async fn history_loaded(
        &mut self,
        channel: ChannelId,
        older: bool,
        result: Result<HistoryResponse, Failure>,
    ) {
        match result {
            Ok(page) => {
                self.chat.history(channel, page.messages, page.has_more);
                // A large window may need more than one page.
                self.fill_window(channel);
            }
            Err(failure) => {
                // The next tick or channel switch tries again.
                let log = self.chat.log(channel);
                if older {
                    log.loading_older = false;
                } else {
                    log.history = History::NotLoaded;
                }
                self.rest_failed("Could not load messages", failure).await;
            }
        }
    }

    async fn rest_failed(&mut self, context: &str, failure: Failure) {
        match failure {
            Failure::Unauthorized => self.session_expired().await,
            Failure::Other(reason) => self.error = Some(format!("{context}: {reason}")),
        }
    }

    async fn session_expired(&mut self) {
        let message = "Your session has expired. Sign in again.".to_owned();
        self.sign_out(Some(message)).await;
    }

    // ---- connection -------------------------------------------------------

    fn may_connect(&self) -> bool {
        self.token.is_some() && self.status != ConnectionState::UpdateRequired
    }

    /// Abandons the current socket or attempt.
    fn drop_connection(&mut self) {
        self.generation += 1;
        self.socket = None;
        self.ready = false;
    }

    fn connect(&mut self, delay: Duration) {
        self.drop_connection();
        // The idle timeout also bounds the connection attempt.
        self.last_rx_ms = self.deps.clock.now_ms() + delay.as_millis() as u64;

        let generation = self.generation;
        let base = self.config.server_url.trim_end_matches('/');
        // `http` becomes `ws` and `https` becomes `wss`.
        let base = match base.strip_prefix("http") {
            Some(rest) => format!("ws{rest}"),
            None => base.to_owned(),
        };
        let url = format!("{base}{}", ws::PATH);
        let socket = self.deps.socket.clone();
        let clock = self.deps.clock.clone();
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            if !delay.is_zero() {
                clock.sleep(delay).await;
            }
            let result = socket.connect(url).await;
            let _ = tx.unbounded_send(Msg::Connected { generation, result });
        }));
    }

    fn connected(&mut self, result: PlatformResult<SocketConnection>) {
        let connection = match result {
            Ok(connection) => connection,
            Err(e) => {
                tracing::debug!(error = %e, "connect failed");
                return self.connection_lost();
            }
        };
        let Some(token) = self.token.clone() else {
            return;
        };
        let SocketConnection {
            outgoing,
            mut incoming,
        } = connection;
        self.socket = Some(outgoing);
        self.last_rx_ms = self.deps.clock.now_ms();
        self.send_frame(&ClientMsg::Hello {
            token,
            version: self.config.protocol_version,
            resume_from: self.chat.last_seq,
        });

        let generation = self.generation;
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            while let Some(event) = incoming.next().await {
                let closed = matches!(event, SocketEvent::Closed(_));
                if tx
                    .unbounded_send(Msg::Socket { generation, event })
                    .is_err()
                    || closed
                {
                    return;
                }
            }
            let event = SocketEvent::Closed(None);
            let _ = tx.unbounded_send(Msg::Socket { generation, event });
        }));
    }

    fn connection_lost(&mut self) {
        if !self.may_connect() || self.background {
            return;
        }
        self.attempt = self.attempt.saturating_add(1);
        self.status = ConnectionState::Reconnecting {
            attempt: self.attempt,
        };
        let random = Uuid::new_v4().as_u64_pair().0;
        let delay = backoff::delay(
            self.attempt,
            self.config.backoff_base,
            self.config.backoff_max,
            random,
        );
        self.connect(delay);
    }

    fn start_ticker(&self) {
        let clock = self.deps.clock.clone();
        let tx = self.tx.clone();
        let interval = self.config.ping_interval;
        self.deps.spawner.spawn(Box::pin(async move {
            loop {
                clock.sleep(interval).await;
                if tx.unbounded_send(Msg::Tick).is_err() {
                    return;
                }
            }
        }));
    }

    fn tick(&mut self) {
        if !self.may_connect() || self.background {
            return;
        }
        let silent = self.deps.clock.now_ms().saturating_sub(self.last_rx_ms);
        if u128::from(silent) > self.config.idle_timeout.as_millis() {
            self.connection_lost();
        } else if self.ready {
            self.send_frame(&ClientMsg::Ping);
            self.ensure_data();
        }
    }

    fn send_frame(&self, msg: &ClientMsg) {
        let Some(socket) = &self.socket else { return };
        match serde_json::to_string(msg) {
            // A closed socket reports itself through `Msg::Socket`.
            Ok(text) => drop(socket.unbounded_send(text)),
            Err(e) => tracing::error!(error = %e, "could not encode a frame"),
        }
    }

    async fn frame(&mut self, text: &str) {
        self.last_rx_ms = self.deps.clock.now_ms();
        let msg = match serde_json::from_str::<ServerMsg>(text) {
            Ok(msg) => msg,
            // Probably a message type added by a newer server.
            Err(e) => return tracing::warn!(error = %e, "ignoring an unknown frame"),
        };
        match msg {
            ServerMsg::Ready { user, seq, resumed } => {
                self.ready = true;
                self.attempt = 0;
                self.status = ConnectionState::Online;
                self.error = None;
                self.chat.ready(user, seq, resumed);
                let queued: Vec<Uuid> = self
                    .chat
                    .outbox
                    .iter()
                    .filter(|p| p.delivery == Delivery::Queued)
                    .map(|p| p.nonce)
                    .collect();
                for nonce in queued {
                    self.transmit(nonce);
                }
                self.ensure_data();
            }
            ServerMsg::MessageCreated { seq, msg } => self.chat.message_created(seq, msg),
            ServerMsg::Ack { nonce, seq: _ } => self.chat.ack(nonce),
            ServerMsg::Error { code, nonce } => self.server_error(code, nonce).await,
            ServerMsg::Pong => {}
        }
    }

    async fn server_error(&mut self, code: ErrorCode, nonce: Option<Uuid>) {
        match code {
            ErrorCode::Unauthorized => self.session_expired().await,
            ErrorCode::VersionMismatch => {
                self.drop_connection();
                self.status = ConnectionState::UpdateRequired;
                self.error = Some(
                    "This app and the server use different protocol versions. Please update."
                        .to_owned(),
                );
            }
            code => {
                if let Some(nonce) = nonce {
                    self.chat.reject(nonce, code);
                }
                self.error = Some(describe(code).to_owned());
            }
        }
    }
}

fn describe(code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::UnknownChannel => "That channel does not exist.",
        ErrorCode::EmptyMessage => "The message is empty.",
        ErrorCode::MessageTooLong => "The message is too long.",
        ErrorCode::RateLimited => "You are sending messages too quickly.",
        ErrorCode::BadRequest => "The server did not understand the request.",
        _ => "The server reported an error.",
    }
}

async fn fetch<T: DeserializeOwned>(
    http: Arc<dyn Http>,
    request: HttpRequest,
) -> Result<T, Failure> {
    let response = http
        .send(request)
        .await
        .map_err(|e| Failure::Other(e.to_string()))?;
    match response.status {
        200..=299 => {
            serde_json::from_str(&response.body).map_err(|e| Failure::Other(e.to_string()))
        }
        401 => Err(Failure::Unauthorized),
        status => Err(Failure::Other(
            serde_json::from_str::<ApiError>(&response.body)
                .map_or_else(|_| format!("HTTP {status}"), |e| e.message),
        )),
    }
}
