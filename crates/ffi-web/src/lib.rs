//! The core in the browser. Events and view models cross the boundary as JSON;
//! `apps/web/src/types.ts` mirrors their shapes.

#![cfg(target_arch = "wasm32")]

mod browser;

use std::sync::Arc;

use app_core::{
    App, CalendarDate, Config, Deps, Event, Language, MASCOT_VIEW, MascotMove, Observer, Paint,
    PathSegment, Value, ViewModel, mascot_frame,
};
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

    /// The profile picture file; read it when the view model's picture
    /// revision changes.
    pub fn picture(&self) -> Option<Vec<u8>> {
        self.app.picture().map(|file| file.to_vec())
    }
}

/// The texts of one language, for the shell's own labels. Make a new one
/// when the view model's language changes.
#[wasm_bindgen]
pub struct Texts(app_core::Texts);

fn language(code: &str) -> Result<Language, JsError> {
    Language::from_code(code).ok_or_else(|| JsError::new(&format!("unknown language {code}")))
}

#[wasm_bindgen]
impl Texts {
    /// `language` is a code such as `de` and `format_locale` a tag such as
    /// `de-AT`, both as in the view model.
    #[wasm_bindgen(constructor)]
    pub fn new(language_code: &str, format_locale: &str) -> Result<Texts, JsError> {
        let language = language(language_code)?;
        Ok(Self(app_core::Texts::with_formats(language, format_locale)))
    }

    /// The language's code.
    pub fn language(&self) -> String {
        self.0.language().code().to_owned()
    }

    /// Falls back to English, never to the key.
    pub fn get(&self, key: &str) -> String {
        self.0.get(key)
    }

    /// `args` is a JSON object of strings and numbers, such as
    /// `{"count": 3}`.
    pub fn format(&self, key: &str, args: &str) -> Result<String, JsError> {
        let args: serde_json::Map<String, serde_json::Value> = serde_json::from_str(args)?;
        let mut values = Vec::with_capacity(args.len());
        for (name, value) in &args {
            let value = match value {
                serde_json::Value::String(text) => Value::Text(text.clone()),
                serde_json::Value::Number(number) => Value::Number(
                    number
                        .as_f64()
                        .ok_or_else(|| JsError::new("a number out of range"))?,
                ),
                _ => return Err(JsError::new(&format!("{name} must be a string or number"))),
            };
            values.push((name.as_str(), value));
        }
        Ok(self.0.format(key, &values))
    }

    /// `fraction_digits` exactly, if given.
    pub fn number(&self, value: f64, fraction_digits: Option<u8>) -> String {
        self.0.number(value, fraction_digits)
    }

    /// `minor_units` is a whole number in the currency's smallest unit.
    pub fn amount(&self, minor_units: f64, currency: &str) -> String {
        // JavaScript numbers hold whole numbers exactly far beyond any amount.
        self.0.amount(minor_units.round() as i64, currency)
    }

    pub fn duration(&self, minutes: u32) -> String {
        self.0.duration(minutes)
    }

    /// Seven days from the given one, as JSON: `[{weekday, number, name}]`.
    pub fn week(&self, year: i32, month: u8, day: u8) -> String {
        let days: Vec<_> = self
            .0
            .week(CalendarDate { year, month, day })
            .into_iter()
            .map(|day| {
                serde_json::json!({
                    "weekday": day.weekday,
                    "number": day.number,
                    "name": day.name,
                })
            })
            .collect();
        serde_json::Value::Array(days).to_string()
    }
}

fn mascot(name: &str) -> Result<MascotMove, JsError> {
    match name {
        "hello" => Ok(MascotMove::Hello),
        "done" => Ok(MascotMove::Done),
        _ => Err(JsError::new(&format!("unknown mascot move {name}"))),
    }
}

/// An SVG `viewBox` that every mascot frame fits in.
#[wasm_bindgen(js_name = mascotViewBox)]
pub fn mascot_view_box() -> String {
    MASCOT_VIEW.map(|n| n.to_string()).join(" ")
}

/// How long a move takes, in milliseconds. The frame at that time is the pose
/// that is held.
#[wasm_bindgen(js_name = mascotDuration)]
pub fn mascot_duration(name: &str) -> Result<u32, JsError> {
    Ok(mascot(name)?.duration_ms())
}

/// The paths of a frame, as JSON: `[{d, fill, stroke, width, opacity}]`, with
/// colours ready for SVG attributes.
#[wasm_bindgen(js_name = mascotFrame)]
pub fn mascot_shapes(name: &str, at_ms: u32) -> Result<String, JsError> {
    let colour = |paint: Option<Paint>| match paint {
        Some(Paint::Rgb { value }) => format!("#{value:06x}"),
        Some(Paint::InkSoft) => "var(--ink-soft)".to_owned(),
        None => "none".to_owned(),
    };
    let shapes: Vec<_> = mascot_frame(mascot(name)?, at_ms)
        .into_iter()
        .map(|shape| {
            let d: String = shape
                .path
                .iter()
                .map(|segment| match *segment {
                    PathSegment::Move { x, y } => format!("M{x:.2} {y:.2}"),
                    PathSegment::Line { x, y } => format!("L{x:.2} {y:.2}"),
                    PathSegment::Curve {
                        x1,
                        y1,
                        x2,
                        y2,
                        x,
                        y,
                    } => format!("C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {x:.2} {y:.2}"),
                    PathSegment::Close => "Z".to_owned(),
                })
                .collect();
            serde_json::json!({
                "d": d,
                "fill": colour(shape.fill),
                "stroke": colour(shape.stroke),
                "width": shape.width,
                "opacity": shape.opacity,
            })
        })
        .collect();
    Ok(serde_json::Value::Array(shapes).to_string())
}

/// Every language code, in the order a picker shows them.
#[wasm_bindgen(js_name = languages)]
pub fn languages() -> Vec<String> {
    Language::ALL
        .into_iter()
        .map(|language| language.code().to_owned())
        .collect()
}

/// A language's name for itself, such as "Deutsch".
#[wasm_bindgen(js_name = languageName)]
pub fn language_name(language_code: &str) -> Result<String, JsError> {
    Ok(language(language_code)?.name())
}
