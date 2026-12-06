//! The core for iOS and Android.
//!
//! Observer callbacks arrive on a core thread. Shells must hop to their UI
//! thread before touching UI state.

mod calendar;
mod contacts;
mod households;
mod inventory;
mod mascot;
mod notes;
mod profile;
mod tasks;
mod texts;
mod types;

use std::path::PathBuf;
use std::sync::Arc;

use app_core::{App, Config, Deps, Observer, ViewModel};
use platform::{BoxFuture, Keychain, PlatformError};
use platform_native::{FileStore, NativeClock, NativeHttp, NativeRuntime};

pub use calendar::{CalendarView, ColorChoice, DayCell, DayDetail, EntryRow, EntrySpaceChoice};
pub use contacts::{ContactRow, ContactsView};
pub use households::{
    AvatarView, ConfirmView, HouseholdView, InviteRow, InvitesView, JoinStep, JoinView, MemberRow,
    SpaceChoice, SpacesView, ValidityChoice,
};
pub use inventory::{InventoryRow, InventoryView};
pub use mascot::{
    MascotMove, MascotPaint, MascotSegment, MascotShape, mascot_duration_ms, mascot_frame,
    mascot_view_box,
};
pub use notes::{NoteRow, NotesView};
pub use profile::{
    ChoiceRow, OnboardingStep, OnboardingView, ProfileErrors, ProfileView, RegionSetting,
    RegionView, SettingView,
};
pub use tasks::{AssigneeChoice, RepeatKind, RoutineRow, SyncView, TaskRow, TasksView};
pub use texts::{
    CalendarDate, DateLength, TextArg, TextValue, Texts, WeekDay, all_languages, language_name,
};
pub use types::{
    Appearance, ChannelRow, Connection, Delivery, Destination, HouseholdEvent, HouseholdSnapshot,
    Language, MessageRow, UserRow,
};

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum SecureStoreError {
    #[error("secure store failed: {reason}")]
    Failed { reason: String },
}

/// Lets an unexpected exception from the shell become an error, not a panic.
impl From<uniffi::UnexpectedUniFFICallbackError> for SecureStoreError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed {
            reason: error.reason,
        }
    }
}

/// Secrets, implemented by the shell over the iOS Keychain or the Android
/// Keystore.
#[uniffi::export(with_foreign)]
pub trait SecureStore: Send + Sync {
    fn get(&self, key: String) -> Result<Option<String>, SecureStoreError>;
    fn set(&self, key: String, value: String) -> Result<(), SecureStoreError>;
    fn remove(&self, key: String) -> Result<(), SecureStoreError>;
}

/// Implemented by the shell to receive snapshots. It must not throw.
#[uniffi::export(with_foreign)]
pub trait HouseholdObserver: Send + Sync {
    fn changed(&self, snapshot: HouseholdSnapshot);
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum StartError {
    #[error("could not start: {reason}")]
    Failed { reason: String },
}

fn start_error(error: impl std::fmt::Display) -> StartError {
    StartError::Failed {
        reason: error.to_string(),
    }
}

struct ForeignKeychain(Arc<dyn SecureStore>);

fn ready<T: Send + 'static>(
    result: Result<T, SecureStoreError>,
) -> BoxFuture<'static, platform::Result<T>> {
    let result = result.map_err(|e| PlatformError::Storage(e.to_string()));
    Box::pin(async move { result })
}

impl Keychain for ForeignKeychain {
    fn get(&self, key: &str) -> BoxFuture<'static, platform::Result<Option<String>>> {
        ready(self.0.get(key.to_owned()))
    }

    fn set(&self, key: &str, secret: &str) -> BoxFuture<'static, platform::Result<()>> {
        ready(self.0.set(key.to_owned(), secret.to_owned()))
    }

    fn remove(&self, key: &str) -> BoxFuture<'static, platform::Result<()>> {
        ready(self.0.remove(key.to_owned()))
    }
}

struct ForeignObserver(Arc<dyn HouseholdObserver>);

impl Observer for ForeignObserver {
    fn changed(&self, vm: ViewModel) {
        self.0.changed(vm.into());
    }
}

#[derive(uniffi::Object)]
pub struct MobileApp {
    // Fields drop in order: the core is told to stop before its runtime goes.
    app: App,
    _runtime: NativeRuntime,
}

#[uniffi::export]
impl MobileApp {
    /// `data_dir` is a private, writable directory for settings.
    #[uniffi::constructor]
    pub fn new(
        server_url: String,
        data_dir: String,
        secure_store: Arc<dyn SecureStore>,
    ) -> Result<Arc<Self>, StartError> {
        let runtime = NativeRuntime::new().map_err(start_error)?;
        let settings = PathBuf::from(data_dir).join("settings.json");
        let app = App::new(
            Deps {
                http: Arc::new(NativeHttp::new().map_err(start_error)?),
                storage: Arc::new(FileStore::new(settings)),
                keychain: Arc::new(ForeignKeychain(secure_store)),
                clock: Arc::new(NativeClock),
                spawner: Arc::new(runtime.spawner()),
            },
            Config::new(server_url),
        );
        Ok(Arc::new(Self {
            app,
            _runtime: runtime,
        }))
    }

    /// Queues an event. Never blocks.
    pub fn dispatch(&self, event: HouseholdEvent) {
        if let Some(event) = event.into_core() {
            self.app.dispatch(event);
        }
    }

    pub fn subscribe(&self, observer: Arc<dyn HouseholdObserver>) {
        self.app.subscribe(Arc::new(ForeignObserver(observer)));
    }

    pub fn snapshot(&self) -> HouseholdSnapshot {
        self.app.view().into()
    }

    /// The profile picture file; read it when the snapshot's picture revision
    /// changes.
    pub fn picture(&self) -> Option<Vec<u8>> {
        self.app.picture().map(|file| file.to_vec())
    }
}
