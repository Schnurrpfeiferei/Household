//! The core in the browser. Events and view models cross the boundary as JSON;
//! `apps/web/src/types.ts` mirrors their shapes.

#![cfg(target_arch = "wasm32")]

mod browser;

use std::sync::Arc;

use app_core::{App, Config, Deps, Event, Observer, ViewModel};
use wasm_bindgen::prelude::*;

use crate::browser::{BrowserPlatform, BrowserStorage};

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct HouseholdApp {
    app: App,
}

struct Callback(js_sys::Function);

fn encode(vm: &ViewModel) -> String {
    // Plain data with string keys always serialises.
    serde_json::to_string(vm).expect("view model serialises")
}

impl Observer for Callback {
    fn changed(&self, vm: ViewModel) {
        if let Err(error) = self.0.call1(&JsValue::NULL, &JsValue::from(encode(&vm))) {
            console_error(&error);
        }
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(value: &JsValue);
}

#[wasm_bindgen]
impl HouseholdApp {
    /// `server_url` is the HTTP base URL; the WebSocket URL derives from it.
    #[wasm_bindgen(constructor)]
    pub fn new(server_url: &str) -> Result<HouseholdApp, JsError> {
        let platform = Arc::new(BrowserPlatform);
        // Settings persist across tabs. The session stays in its tab, which
        // also lets two tabs sign in as two users.
        let storage = Arc::new(BrowserStorage::local()?);
        let keychain = Arc::new(BrowserStorage::session()?);
        let app = App::new(
            Deps {
                http: platform.clone(),
                socket: platform.clone(),
                storage,
                keychain,
                clock: platform.clone(),
                spawner: platform,
            },
            Config::new(server_url),
        );
        Ok(Self { app })
    }

    /// Sends one event, encoded as JSON.
    pub fn dispatch(&self, event: &str) -> Result<(), JsError> {
        let event: Event = serde_json::from_str(event)?;
        self.app.dispatch(event);
        Ok(())
    }

    /// Calls `on_change` with the view model as JSON, now and after changes.
    pub fn subscribe(&self, on_change: js_sys::Function) {
        self.app.subscribe(Arc::new(Callback(on_change)));
    }

    /// The latest view model as JSON.
    pub fn view(&self) -> String {
        encode(&self.app.view())
    }
}
