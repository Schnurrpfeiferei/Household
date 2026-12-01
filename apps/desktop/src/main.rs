//! Desktop shell: forwards input to the core and draws its view model.
//!
//! ```text
//! desktop [--server URL] [--profile NAME] [--ephemeral]
//! ```
//!
//! `--profile` keeps separate settings and a separate saved session, so that
//! several users can run side by side. `--ephemeral` saves nothing.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod contacts;
mod calendar;
mod gallery;
mod households;
mod keychain;
mod mascot;
mod motion;
mod notes;
mod options;
mod profile;
mod tasks;
mod text_input;
mod theme;
mod ui;
mod view;

use std::borrow::Cow;
use std::sync::Arc;

use anyhow::Context as _;
use app_core::{App as Core, Config, Deps, Event};
use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use platform::memory::MemoryStore;
use platform::{Keychain, Storage};
use platform_native::{FileStore, NativeClock, NativeHttp, NativeRuntime, NativeSocket};
use tracing_subscriber::EnvFilter;

use crate::options::Options;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()))
        .init();
    let options = Options::from_env()?;

    // Kept alive until the UI exits: the core runs on it.
    let runtime = NativeRuntime::new().context("starting the async runtime")?;
    let core = Arc::new(start_core(&options, &runtime)?);

    let app = gpui_platform::application().with_assets(theme::Icons);
    app.run(move |cx: &mut App| {
        let fonts = theme::tokens::FONTS.iter().map(|&f| Cow::Borrowed(f));
        if let Err(error) = cx.text_system().add_fonts(fonts.collect()) {
            tracing::error!(%error, "could not load the fonts; using the system's");
        }
        cx.bind_keys(text_input::key_bindings());
        cx.bind_keys(view::key_bindings());
        cx.on_action(|_: &text_input::Quit, cx| cx.quit());
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        motion::follow_system(cx);

        let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
        let window = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.), px(480.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Household".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let opened = cx.open_window(window, |window, cx| {
            cx.new(|cx| view::HouseholdView::new(core.clone(), window, cx))
        });
        if let Err(error) = opened {
            tracing::error!(%error, "could not open a window");
            return cx.quit();
        }
        cx.activate(true);
    });
    Ok(())
}

fn start_core(options: &Options, runtime: &NativeRuntime) -> anyhow::Result<Core> {
    let (storage, keychain): (Arc<dyn Storage>, Arc<dyn Keychain>) = if options.ephemeral {
        let memory = MemoryStore::default();
        (Arc::new(memory.clone()), Arc::new(memory))
    } else {
        let directory = dirs::config_dir()
            .context("this system has no configuration directory")?
            .join("schnurrpfeiferei-household");
        let file = directory.join(format!("{}.json", options.profile));
        let keychain = keychain::OsKeychain::new(&options.profile);
        (Arc::new(FileStore::new(file)), Arc::new(keychain))
    };
    let core = Core::new(
        Deps {
            http: Arc::new(NativeHttp::new()?),
            socket: Arc::new(NativeSocket),
            storage,
            keychain,
            clock: Arc::new(NativeClock),
            spawner: Arc::new(runtime.spawner()),
        },
        Config::new(&options.server),
    );
    // Read once: a change of system language shows after a restart.
    let languages: Vec<String> = sys_locale::get_locales().collect();
    core.dispatch(Event::SetDeviceRegion {
        locale: languages.first().cloned().unwrap_or_default(),
        utc_offset_minutes: jiff::Zoned::now().offset().seconds() / 60,
    });
    core.dispatch(Event::SetDeviceLanguages { languages });
    core.dispatch(Event::Init);
    Ok(core)
}
