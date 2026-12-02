//! Platform traits over browser APIs.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use futures::StreamExt;
use futures::channel::oneshot;
use gloo_net::http::Request;
use platform::{
    BoxFuture, Clock, Http, HttpRequest, HttpResponse, Keychain, Method, PlatformError, Result,
    Spawner, Storage,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

/// Tasks, timers and fetch.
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
