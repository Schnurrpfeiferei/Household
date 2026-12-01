//! Platform traits over browser APIs.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use futures::StreamExt;
use futures::channel::oneshot;
use gloo_net::http::Request;
use platform::{
    BoxFuture, Clock, Http, HttpRequest, HttpResponse, Keychain, Method, PlatformError, Result,
    Socket, SocketConnection, SocketEvent, Spawner, Storage, unbounded,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{CloseEvent, MessageEvent, WebSocket};

/// Tasks, timers, fetch and WebSocket.
pub struct BrowserPlatform;

impl Spawner for BrowserPlatform {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        spawn_local(task);
    }
}

impl Clock for BrowserPlatform {
    fn now_ms(&self) -> u64 {
        js_sys::Date::now() as u64
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let millis = u32::try_from(duration.as_millis()).unwrap_or(u32::MAX);
        Box::pin(gloo_timers::future::TimeoutFuture::new(millis))
    }
}

fn network(error: impl std::fmt::Display) -> PlatformError {
    PlatformError::Network(error.to_string())
}

fn js_network(error: JsValue) -> PlatformError {
    PlatformError::Network(format!("{error:?}"))
}

impl Http for BrowserPlatform {
    fn send(&self, request: HttpRequest) -> BoxFuture<'static, Result<HttpResponse>> {
        Box::pin(async move {
            let mut builder = match request.method {
                Method::Get => Request::get(&request.url),
                Method::Post => Request::post(&request.url),
                Method::Put => Request::put(&request.url),
                Method::Delete => Request::delete(&request.url),
            };
            if let Some(token) = &request.bearer {
                builder = builder.header("Authorization", &format!("Bearer {token}"));
            }
            let built = match request.json_body {
                Some(body) => builder
                    .header("Content-Type", "application/json")
                    .body(body),
                None => builder.build(),
            }
            .map_err(network)?;
            let response = built.send().await.map_err(network)?;
            let status = response.status();
            let body = response.text().await.map_err(network)?;
            Ok(HttpResponse { status, body })
        })
    }
}

impl Socket for BrowserPlatform {
    fn connect(&self, url: String) -> BoxFuture<'static, Result<SocketConnection>> {
        Box::pin(connect(url))
    }
}

async fn connect(url: String) -> Result<SocketConnection> {
    let socket = WebSocket::new(&url).map_err(js_network)?;
    let (outgoing, mut from_core) = unbounded::<String>();
    let (to_core, incoming) = unbounded();
    // Resolved by whichever comes first: the socket opening or closing.
    let (opened, open) = oneshot::channel::<bool>();
    let opened = Rc::new(Cell::new(Some(opened)));
    let resolve = |slot: &Cell<Option<oneshot::Sender<bool>>>, value| {
        if let Some(sender) = slot.take() {
            let _ = sender.send(value);
        }
    };

    let slot = opened.clone();
    let on_open = Closure::<dyn FnMut()>::new(move || resolve(&slot, true));
    let messages = to_core.clone();
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        // Binary frames are unused.
        if let Some(text) = event.data().as_string() {
            let _ = messages.unbounded_send(SocketEvent::Text(text));
        }
    });
    // An error is always followed by a close, so only the close is handled.
    let on_close = Closure::<dyn FnMut(CloseEvent)>::new(move |event: CloseEvent| {
        resolve(&opened, false);
        let _ = to_core.unbounded_send(SocketEvent::Closed(Some(event.reason())));
        // Ends the receiving side.
        to_core.close_channel();
    });
    socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));

    // Owns the socket and its callbacks, and releases them when dropped.
    let guard = Guard {
        socket,
        _on_open: on_open,
        _on_message: on_message,
        _on_close: on_close,
    };
    if open.await != Ok(true) {
        return Err(PlatformError::Network("could not connect".into()));
    }

    spawn_local(async move {
        while let Some(text) = from_core.next().await {
            // Fails only on a closing socket, which `on_close` reports.
            let _ = guard.socket.send_with_str(&text);
        }
        // The core dropped the connection: dropping `guard` closes it.
        drop(guard);
    });
    Ok(SocketConnection { outgoing, incoming })
}

struct Guard {
    socket: WebSocket,
    _on_open: Closure<dyn FnMut()>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_close: Closure<dyn FnMut(CloseEvent)>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        // Detach first, so the browser never calls a freed closure.
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        let _ = self.socket.close();
    }
}

/// `localStorage` or `sessionStorage`.
///
/// Browsers offer no secret store that scripts can use and other scripts on
/// the page cannot, so the session token is only as safe as the page is.
pub struct BrowserStorage(web_sys::Storage);

impl BrowserStorage {
    pub fn local() -> std::result::Result<Self, JsError> {
        Self::open(|window| window.local_storage())
    }

    pub fn session() -> std::result::Result<Self, JsError> {
        Self::open(|window| window.session_storage())
    }

    fn open(
        pick: impl FnOnce(&web_sys::Window) -> std::result::Result<Option<web_sys::Storage>, JsValue>,
    ) -> std::result::Result<Self, JsError> {
        web_sys::window()
            .and_then(|window| pick(&window).ok().flatten())
            .map(Self)
            .ok_or_else(|| JsError::new("browser storage is unavailable"))
    }

    fn read(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
        let result = self.0.get_item(key).map_err(storage);
        Box::pin(async move { result })
    }

    fn write(&self, key: &str, value: &str) -> BoxFuture<'static, Result<()>> {
        let result = self.0.set_item(key, value).map_err(storage);
        Box::pin(async move { result })
    }

    fn delete(&self, key: &str) -> BoxFuture<'static, Result<()>> {
        let result = self.0.remove_item(key).map_err(storage);
        Box::pin(async move { result })
    }
}

fn storage(error: JsValue) -> PlatformError {
    PlatformError::Storage(format!("{error:?}"))
}

impl Storage for BrowserStorage {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
        self.read(key)
    }

    fn set(&self, key: &str, value: &str) -> BoxFuture<'static, Result<()>> {
        self.write(key, value)
    }

    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>> {
        self.delete(key)
    }
}

impl Keychain for BrowserStorage {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
        self.read(key)
    }

    fn set(&self, key: &str, secret: &str) -> BoxFuture<'static, Result<()>> {
        self.write(key, secret)
    }

    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>> {
        self.delete(key)
    }
}
