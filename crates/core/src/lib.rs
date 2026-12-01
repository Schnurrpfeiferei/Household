//! The client core. Shells send [`Event`]s down and draw the [`ViewModel`]
//! snapshots that come back. All logic, state and networking live here.
//!
//! The core never blocks the caller and names no async runtime: it runs one
//! actor task on the [`Spawner`](platform::Spawner) it is given, and does all
//! I/O through the [`platform`] traits.

mod actor;
mod admin;
mod backoff;
mod contacts;
mod event;
mod households;
mod invite;
mod mascot;
mod navigation;
mod notes;
mod notice;
mod profile;
mod state;
mod tasks;
mod view;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use platform::{
    Clock, Http, Keychain, MaybeSend, MaybeSync, Socket, Spawner, Storage, UnboundedSender,
    unbounded,
};

pub use event::Event;
pub use i18n::{CalendarDate, DateLength, Language, Texts, Value, WeekDay};
pub use mascot::{MASCOT_VIEW, MascotMove, MascotShape, Paint, PathSegment, mascot_frame};
pub use protocol::profile::picture_type;
pub use protocol::rest::RegistrationMode;
pub use protocol::{ChannelId, UserId, Uuid};
pub use view::{
    AdminView, Appearance, AssigneeChoice, AvatarView, ChannelRow, ChoiceRow, ConfirmView,
    ConnectionState, ContactRow, ContactsView, DeliveryStatus, Destination, HouseholdView,
    InviteRow, InviteStep, InviteView, InvitesView, JoinStep, JoinView, MemberRow, MessageRow,
    OnboardingStep, OnboardingView, ProfileErrors, ProfileView, RegionSetting, RegionView,
    SettingView, SpaceChoice, SpacesView, SyncView, TaskRow, TasksView, UserRow, ValidityChoice,
    ViewModel,
    ConnectionState, DeliveryStatus, Destination, HouseholdView, InviteRow, InviteStep, InviteView,
    InvitesView, JoinStep, JoinView, MemberRow, MessageRow, NoteRow, NotesView, OnboardingStep,
    OnboardingView, ProfileErrors, ProfileView, RegionSetting, RegionView, SettingView,
    SpaceChoice, SpacesView, SyncView, TaskRow, TasksView, UserRow, ValidityChoice, ViewModel,
};

use actor::{Actor, Msg};

/// Platform implementations, injected at startup.
pub struct Deps {
    pub http: Arc<dyn Http>,
    pub socket: Arc<dyn Socket>,
    pub storage: Arc<dyn Storage>,
    pub keychain: Arc<dyn Keychain>,
    pub clock: Arc<dyn Clock>,
    pub spawner: Arc<dyn Spawner>,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Base HTTP(S) URL of the server, for example `http://127.0.0.1:8080`.
    pub server_url: String,
    /// Version announced in the handshake. Only tests change it.
    pub protocol_version: u32,
    /// How often to ping the server and check that it is still there.
    pub ping_interval: Duration,
    /// Reconnect if nothing arrives for this long.
    pub idle_timeout: Duration,
    /// First reconnect delay. It doubles on each further failure.
    pub backoff_base: Duration,
    pub backoff_max: Duration,
    /// Messages fetched per history request and shown per window step.
    pub page_size: u32,
}

impl Config {
    pub fn new(server_url: impl Into<String>) -> Self {
        Self {
            server_url: server_url.into(),
            protocol_version: protocol::PROTOCOL_VERSION,
            ping_interval: Duration::from_secs(20),
            idle_timeout: Duration::from_secs(45),
            backoff_base: Duration::from_millis(500),
            backoff_max: Duration::from_secs(30),
            page_size: protocol::DEFAULT_PAGE_SIZE,
        }
    }
}

/// Receives a snapshot every time the view model changes.
///
/// Calls arrive one at a time, but on whichever thread runs the core, so a
/// shell must hop to its UI thread before touching UI state.
pub trait Observer: MaybeSend + MaybeSync {
    fn changed(&self, vm: ViewModel);
}

/// Handle to a running core. Dropping it shuts the core down.
pub struct App {
    tx: UnboundedSender<Msg>,
    view: Arc<Mutex<ViewModel>>,
    picture: Arc<Mutex<Option<Arc<[u8]>>>>,
}

impl App {
    pub fn new(deps: Deps, config: Config) -> Self {
        let (tx, rx) = unbounded();
        let view = Arc::new(Mutex::new(ViewModel::default()));
        let spawner = deps.spawner.clone();
        let picture = Arc::new(Mutex::new(None));
        let actor = Actor::new(deps, config, tx.clone(), view.clone(), picture.clone());
        spawner.spawn(Box::pin(actor.run(rx)));
        Self { tx, view, picture }
    }

    /// The signed-in person's profile picture file, kept out of the view model
    /// because it is large. Read it when
    /// [`ProfileView::picture_revision`] changes.
    pub fn picture(&self) -> Option<Arc<[u8]>> {
        self.picture
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Queues an event. Never blocks.
    pub fn dispatch(&self, event: Event) {
        // Fails only if the executor has already been torn down.
        let _ = self.tx.unbounded_send(Msg::Event(event));
    }

    /// Registers an observer. It is called soon with the current snapshot and
    /// then after every change.
    pub fn subscribe(&self, observer: Arc<dyn Observer>) {
        let _ = self.tx.unbounded_send(Msg::Subscribe(observer));
    }

    /// The latest snapshot.
    pub fn view(&self) -> ViewModel {
        self.view
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.tx.unbounded_send(Msg::Shutdown);
    }
}
