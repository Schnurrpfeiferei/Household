//! View models: plain data that crosses FFI and serialises for the web.

use i18n::Language;
use protocol::rest::RegistrationMode;
use protocol::task::RepeatKind;

pub use crate::view::profile::{
    ChoiceRow, OnboardingStep, OnboardingView, ProfileErrors, ProfileView, RegionSetting,
    RegionView, SettingView,
};

mod profile;
use protocol::{ChannelId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConnectionState {
    #[default]
    LoggedOut,
    SigningIn,
    Connecting,
    Online,
    Reconnecting {
        attempt: u32,
    },
    /// Disconnected on purpose while the app is in the background.
    Offline,
    /// The server rejected this build's protocol version.
    UpdateRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserRow {
    pub id: UserId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelRow {
    pub id: ChannelId,
    pub name: String,
    pub selected: bool,
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    /// Stored by the server.
    Sent,
    /// Waiting for the server to confirm it.
    Sending,
    /// Rejected. The user may retry or discard it.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageRow {
    /// Stable identity for list diffing: the message nonce.
    pub key: String,
    pub author: String,
    pub text: String,
    pub sent_at_ms: u64,
    pub mine: bool,
    pub status: DeliveryStatus,
    /// Server sequence number, once the core has received the message back.
    pub seq: Option<u64>,
}

/// The screen the shell draws once somebody is signed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    #[default]
    Today,
    Kitchen,
    Money,
    Home,
    /// The menu of the settings categories below.
    Settings,
    /// One's own profile, password and sign-out: a settings category.
    Profile,
    /// How the app looks on this device: a settings category.
    Appearance,
    /// The spaces, and the current household's members and invites: a
    /// settings category.
    Household,
    /// Server-wide settings: a settings category. Only the web app draws it,
    /// and the view model names it only for the admin.
    Admin,
    /// Licences and versions: a settings category.
    About,
}

/// A part of the Home area that has a page of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeSection {
    Tasks,
    Contacts,
    Inventory,
    Notes,
    Routines,
    Calendar,
}

impl HomeSection {
    /// Every section, in the order the overview lists them.
    pub const ALL: [Self; 6] = [
        Self::Tasks,
        Self::Contacts,
        Self::Inventory,
        Self::Notes,
        Self::Routines,
        Self::Calendar,
    ];
}

/// One entry of the Home overview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeEntry {
    pub section: HomeSection,
    /// How many items the section holds right now, if that is a useful thing
    /// to say about it.
    pub count: Option<u32>,
}

/// Which colour theme to draw. `System` follows the device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    /// The value kept in device storage.
    pub(crate) fn saved(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub(crate) fn from_saved(saved: &str) -> Option<Self> {
        [Self::System, Self::Light, Self::Dark]
            .into_iter()
            .find(|appearance| appearance.saved() == saved)
    }
}

/// What the admin page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminView {
    /// Who may register; `None` while the server has not said.
    pub registration: Option<RegistrationMode>,
    /// The settings are being fetched.
    pub loading: bool,
    /// A change is on its way to the server.
    pub saving: bool,
    pub invites: InvitesView,
}

/// The server invites of the admin page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitesView {
    /// The open invites, newest first; `None` while the server has not said.
    pub list: Option<Vec<InviteRow>>,
    /// The list is being fetched.
    pub loading: bool,
    /// A new invite is being created.
    pub creating: bool,
    /// The invite being cancelled.
    pub cancelling: Option<u64>,
    /// The path and fragment of the link just created, to follow the web app's
    /// own origin. Shown until dismissed or the page is left.
    pub new_link: Option<String>,
    /// How long a new link can work.
    pub validity: Vec<ValidityChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteRow {
    pub id: u64,
    /// When it was created, in words.
    pub created: String,
    /// When it stops working, in words.
    pub expires: String,
    /// The name of its cancel button.
    pub cancel_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidityChoice {
    pub days: u32,
    pub label: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InviteStep {
    /// The server has not said yet whether the link works.
    Checking,
    /// Show the registration form.
    Register,
    /// Somebody is signed in, and the link is for a new account.
    SignedIn,
    /// The link does not work.
    Refused,
}

/// An invite link that was opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteView {
    pub step: InviteStep,
    /// What to tell the person about the link.
    pub note: String,
}

/// A person as a coloured circle with their initials. Nobody's picture is
/// shared with others, so this is all there is to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarView {
    pub initials: String,
    /// Which of the four area colours, from 0 to 3. A person keeps theirs.
    pub tone: u8,
}

/// A space to switch to: the personal one, or a household.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceChoice {
    /// `None` is the personal space.
    pub id: Option<u64>,
    pub name: String,
    pub selected: bool,
    /// The first people in it. The personal space has only oneself.
    pub avatars: Vec<AvatarView>,
    /// How many more people there are than `avatars` shows.
    pub more: u32,
}

/// What the space switcher and the household screen show.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpacesView {
    /// The personal space first, then the households.
    pub spaces: Vec<SpaceChoice>,
    /// The name of the current space.
    pub current: String,
    /// The server has not listed the households yet.
    pub loading: bool,
    /// A new household is being created.
    pub creating: bool,
    /// What is wrong with the name entered for a new household.
    pub name_error: Option<String>,
    /// Changes when the shell should empty its fields for a name and a link.
    pub form_revision: u64,
    /// News about a membership, such as having joined or been removed. Put
    /// away with [`DismissError`](crate::Event::DismissError).
    pub notice: Option<String>,
    /// The current space's household; `None` in the personal space.
    pub household: Option<HouseholdView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdView {
    pub id: u64,
    pub name: String,
    /// One's own role, in words.
    pub role: String,
    /// `None` while the server has not said.
    pub members: Option<Vec<MemberRow>>,
    pub loading: bool,
    /// Present for owners.
    pub invites: Option<InvitesView>,
    /// The whole address of the link just created, for shells without an
    /// origin of their own.
    pub share_link: Option<String>,
    pub can_leave: bool,
    /// Why leaving is not possible.
    pub leave_note: Option<String>,
    /// The member being removed, oneself when leaving.
    pub removing: Option<UserId>,
    /// A question to answer before something that cannot be taken back.
    pub confirm: Option<ConfirmView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberRow {
    pub id: UserId,
    /// The handle with its `@`, or words for someone without one.
    pub name: String,
    pub role: String,
    pub you: bool,
    pub can_remove: bool,
    /// The name of the remove button.
    pub remove_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmView {
    pub title: String,
    pub note: String,
    /// The label of the button that goes ahead.
    pub action: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JoinStep {
    /// The server has not said yet whether the link works.
    Checking,
    /// Accept or decline.
    Offer,
    /// Show the sign-in form along with the invite.
    SignIn,
    /// Accepted, and waiting for the server.
    Joining,
    /// The server could not be asked. Opening the link again retries.
    Unchecked,
    /// The link does not work.
    Refused,
}

/// A household invite that was opened, shown instead of the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinView {
    pub step: JoinStep,
    /// Who invites to what, once known.
    pub title: String,
    pub note: String,
    /// The label of the button that sends
    /// [`DismissInvite`](crate::Event::DismissInvite).
    pub dismiss_label: String,
    /// The same invite as a link that opens a mobile app, for a web shell on a
    /// phone to offer while the link may still be good.
    pub app_link: Option<String>,
}

/// One task, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRow {
    /// What to send in [`SetTaskDone`](crate::Event::SetTaskDone). Opaque, and
    /// stable while the row exists: a task made offline keeps working after
    /// the server has given it its own id.
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    /// `YYYY-MM-DD`, for a date field.
    pub due: Option<String>,
    /// The due day in words, in the language and locale in use.
    pub due_text: Option<String>,
    /// Due before today and not done.
    pub overdue: bool,
    pub done: bool,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    /// Who it is for, as a handle; `None` without an assignee.
    pub assignee: Option<String>,
    /// The name of the space it belongs to.
    pub space: String,
    /// The name of the tick box, which says what ticking it does.
    pub toggle_label: String,
}

/// One recurring task, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineRow {
    /// What to send in the events about recurring tasks. Opaque, like
    /// [`TaskRow::id`].
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    pub kind: RepeatKind,
    /// The kind in words.
    pub kind_label: String,
    /// Whole days between checks, to fill the edit form.
    pub every_days: u16,
    /// "Every 3 days".
    pub every_text: String,
    /// `YYYY-MM-DD`: the day it is due from.
    pub due: Option<String>,
    /// Due today or earlier: it belongs under "To do", not "Later".
    pub due_now: bool,
    /// How many days past its due day it is; 0 when not late.
    pub late_days: u32,
    /// "3 days late", "Due today" or "Due in 2 days".
    pub status_text: String,
    /// When it was last checked in words, or that it never was.
    pub checked_text: String,
    /// There is a check to take back.
    pub can_undo: bool,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    /// The name of the space it belongs to.
    pub space: String,
    /// The names of its controls, which say what they do and to what.
    pub check_label: String,
    pub undo_label: String,
    pub edit_label: String,
    pub delete_label: String,
}

/// A person a task can be given to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssigneeChoice {
    pub id: UserId,
    pub name: String,
}

/// Whether the device can reach the server, and what waits for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncView {
    pub offline: bool,
    /// Changes made here that the server has not taken yet.
    pub waiting: u32,
    /// Both in words; empty when online with nothing waiting.
    pub text: String,
}

/// What the task screens show. Present while somebody is signed in, and also
/// without a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasksView {
    /// The tasks of the current space: open ones first by due day, then done
    /// ones.
    pub home: Vec<TaskRow>,
    /// Open tasks of every space due today or earlier.
    pub today: Vec<TaskRow>,
    /// The recurring tasks of the current space and the kind chosen, due ones
    /// first, overdue before the rest and then by due day.
    pub routines: Vec<RoutineRow>,
    /// The recurring tasks of every space that are due, overdue first.
    pub routines_today: Vec<RoutineRow>,
    /// The kind `routines` is limited to; `None` shows every kind.
    pub routine_filter: Option<RepeatKind>,
    /// Who a new task in the current space can be given to. Empty in the
    /// personal space.
    pub assignees: Vec<AssigneeChoice>,
    pub sync: SyncView,
}

/// One contact, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactRow {
    /// What to send in [`EditContact`](crate::Event::EditContact) and
    /// [`DeleteContact`](crate::Event::DeleteContact). Opaque, and stable while
    /// the row exists.
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
    /// A `tel:` address for the system to open; only with a phone number.
    pub call_link: Option<String>,
    /// A `mailto:` address for the system to open; only with an email address.
    pub email_link: Option<String>,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    /// The names of the call, write, edit and delete controls, which say whom
    /// they are for.
    pub call_label: String,
    pub email_label: String,
    pub edit_label: String,
    pub delete_label: String,
}

/// What the contact screen shows. Present while somebody is signed in, and
/// also without a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactsView {
    /// The current space's contacts that match the search, by name.
    pub rows: Vec<ContactRow>,
    /// How many contacts the current space has, whatever the search.
    pub total: u32,
    /// Counts the adds and edits the core accepted, so that a form can tell
    /// that what was typed was saved and can be emptied, and not refused.
    pub saved: u32,
    pub sync: SyncView,
}

/// One inventory item, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryRow {
    /// What to send in [`EditItem`](crate::Event::EditItem) and
    /// [`DeleteItem`](crate::Event::DeleteItem). Opaque, and stable while the
    /// row exists.
    pub id: String,
    pub name: String,
    pub place: Option<String>,
    /// 1 or more.
    pub quantity: u32,
    pub note: Option<String>,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    /// The names of the edit and delete controls, which say which item they
    /// are for.
    pub edit_label: String,
    pub delete_label: String,
}

/// What the inventory screen shows. Present while somebody is signed in, and
/// also without a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryView {
    /// The current space's items that match the search, by name.
    pub rows: Vec<InventoryRow>,
    /// How many items the current space has, whatever the search.
    pub total: u32,
    /// Counts the adds and edits the core accepted, so that a form can tell
    /// that what was typed was saved and can be emptied, and not refused.
    pub saved: u32,
    pub sync: SyncView,
}

/// One note, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteRow {
    /// What to send in the note events. Opaque, and stable while the row
    /// exists: a note made offline keeps working after the server has given it
    /// its own id.
    pub id: String,
    /// What the person wrote as a title, to fill an edit form.
    pub title: Option<String>,
    /// The whole text, to fill an edit form.
    pub text: Option<String>,
    /// The title, or the first line of the text when there is no title.
    pub heading: String,
    /// The start of the text after the heading; `None` when nothing follows.
    pub snippet: Option<String>,
    /// When it was made, in words, in the language and locale in use.
    pub created_text: String,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
}

/// What the note screens show. Present while somebody is signed in, and also
/// without a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesView {
    /// The notes of the current space that match the search, newest first.
    pub rows: Vec<NoteRow>,
    /// What is being searched for.
    pub search: String,
    /// A search is active, so an empty list means "no match".
    pub searching: bool,
}

/// One calendar entry, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryRow {
    /// What [`Event::EditEntry`](crate::Event) and `DeleteEntry` take. Opaque
    /// and stable while the row exists.
    pub id: String,
    pub title: String,
    /// The name of a design token, one of [`ColorChoice::id`].
    pub color: String,
    /// The colour in words, so that colour is never the only sign.
    pub color_name: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    pub day_text: Option<String>,
    /// Who made it, as a handle.
    pub owner: String,
    /// The name of the space it belongs to.
    pub space: String,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
}

/// A colour an entry may have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorChoice {
    /// A design token name.
    pub id: String,
    pub name: String,
}

/// Where a new entry can go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntrySpaceChoice {
    /// The household's id; `None` for the personal calendar.
    pub household: Option<u64>,
    pub name: String,
}

/// One day of the month grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayCell {
    /// `YYYY-MM-DD`, to send in [`Event::SelectDay`](crate::Event).
    pub day: String,
    /// The day of the month.
    pub number: String,
    /// In the month on show; the others only fill the weeks.
    pub in_month: bool,
    pub today: bool,
    pub selected: bool,
    /// Colours of up to three entries, as design token names.
    pub markers: Vec<String>,
    /// Entries beyond the markers.
    pub more: u32,
    /// The date and the number of entries in words.
    pub label: String,
}

/// The entries of the selected day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayDetail {
    pub day: String,
    /// The date in words.
    pub title: String,
    pub entries: Vec<EntryRow>,
}

/// What the calendar screens show. Present while somebody is signed in, and
/// also without a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarView {
    /// `YYYY-MM` of the month on show.
    pub month: String,
    pub month_title: String,
    /// Seven short names, Monday first.
    pub weekdays: Vec<String>,
    /// Whole weeks starting on Monday.
    pub cells: Vec<DayCell>,
    /// The month on show is the current one.
    pub on_today: bool,
    pub selected: Option<DayDetail>,
    pub today: Vec<EntryRow>,
    pub tomorrow: Vec<EntryRow>,
    pub colors: Vec<ColorChoice>,
    /// Where a new entry can go: the personal calendar and each household.
    pub spaces: Vec<EntrySpaceChoice>,
    /// The space a new entry starts in: the current one.
    pub default_space: Option<u64>,
    pub sync: SyncView,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewModel {
    pub connection: ConnectionState,
    pub me: Option<UserRow>,
    pub destination: Destination,
    /// The page of the Home area that is open; `None` shows the overview.
    /// Meaningful only while `destination` is `Home`.
    pub home_section: Option<HomeSection>,
    /// What the Home overview lists. Present while somebody is signed in.
    pub home_overview: Vec<HomeEntry>,
    /// The categories the settings menu lists, in order. Each is a page with a
    /// way back to the menu. Includes `Admin` only for the admin; shells that
    /// cannot draw a category leave it out. Present while somebody is signed
    /// in.
    pub settings_menu: Vec<Destination>,
    /// The opened address names no screen this person may see. Shells with
    /// addresses draw a "not found" page instead of everything else.
    pub not_found: bool,
    /// The path of the shown screen, for shells with addresses.
    pub address: String,
    /// Present only for the admin.
    pub admin: Option<AdminView>,
    /// Present while an invite link is open. Only shells with addresses open
    /// one.
    pub invite: Option<InviteView>,
    /// Present while somebody is signed in.
    pub spaces: Option<SpacesView>,
    /// Present while somebody is signed in.
    pub tasks: Option<TasksView>,
    /// Present while somebody is signed in.
    pub contacts: Option<ContactsView>,
    /// The search the contact list is filtered by.
    pub contact_query: String,
    /// The home inventory; see [`InventoryView`].
    pub inventory: Option<InventoryView>,
    /// The search the inventory is filtered by.
    pub item_query: String,
    /// Present while somebody is signed in.
    pub notes: Option<NotesView>,
    /// Present while somebody is signed in.
    pub calendar: Option<CalendarView>,
    /// A household invite waiting for an answer. While present it is shown
    /// instead of the app, with the sign-in form when nobody is signed in.
    pub join: Option<JoinView>,
    /// Saved on this device.
    pub appearance: Appearance,
    /// The language every text is in: the chosen one, or else the device's.
    pub language: Language,
    /// The locale numbers and dates are written for, such as `de-AT`.
    pub format_locale: String,
    /// Signed in, and not yet known whether the wizard is due: show that the
    /// profile is loading instead of the app.
    pub awaiting_profile: bool,
    /// The wizard, which is shown instead of the app while present.
    pub onboarding: Option<OnboardingView>,
    /// The signed-in person's profile, once the server has sent it.
    pub profile: Option<ProfileView>,
    /// The connection state in words.
    pub status: String,
    /// Email used last time, to prefill the sign-in form.
    pub last_email: String,
    pub channels: Vec<ChannelRow>,
    pub selected_channel: Option<ChannelId>,
    /// A window onto the selected channel, oldest first.
    pub messages: Vec<MessageRow>,
    pub has_older: bool,
    pub has_newer: bool,
    /// History of the selected channel is being fetched.
    pub loading: bool,
    pub draft: String,
    /// Changes whenever the core itself replaces the draft (send, channel
    /// switch). Shells with native text fields overwrite their text only then,
    /// so that echoes of their own typing never move the cursor.
    pub draft_revision: u64,
    /// In [`language`](Self::language).
    pub error: Option<String>,
    /// Good news about something the person asked for, such as a saved
    /// profile. In [`language`](Self::language). The news of a changed
    /// password is `password_info`, which belongs under the password form.
    pub info: Option<String>,
    /// The password was changed. In [`language`](Self::language).
    pub password_info: Option<String>,
    /// A request to change the password is on its way.
    pub changing_password: bool,
}
