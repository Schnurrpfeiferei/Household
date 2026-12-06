use protocol::rest::RegistrationMode;
use protocol::task::RepeatKind;
use protocol::{ChannelId, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::view::{Appearance, Destination, HomeSection, RegionSetting};

/// User input and lifecycle notifications sent by a shell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// Restore the previous session, if any. Send once at startup.
    Init,
    /// Sign in with an existing account.
    Login {
        email: String,
        password: String,
    },
    /// Create an account and sign in. The first account on a server is its
    /// admin. While an invite link is open, registering uses it.
    Register {
        email: String,
        password: String,
    },
    /// Signing out also ends the session on the server.
    Logout,
    ChangePassword {
        current_password: String,
        new_password: String,
    },
    SelectChannel {
        channel: ChannelId,
    },
    /// The composer text of the selected channel changed.
    SetDraft {
        text: String,
    },
    SendMessage {
        channel: ChannelId,
        text: String,
    },
    /// Send a failed message again.
    RetryMessage {
        nonce: Uuid,
    },
    /// Drop a failed message.
    DiscardMessage {
        nonce: Uuid,
    },
    /// Show one more page of older messages, fetching it if needed.
    LoadOlder,
    /// Choose which range of the selected channel the view model carries:
    /// `limit` messages ending `skip_newest` messages before the newest.
    SetWindow {
        skip_newest: u32,
        limit: u32,
    },
    /// The app returned to the foreground. Checks the session at once and
    /// fetches what changed meanwhile.
    Foreground,
    /// The app moved to the background. Stops polling the server.
    Background,
    DismissError,
    /// Show another screen.
    Navigate {
        to: Destination,
    },
    /// Open a page of the Home area, or the overview with `None`. Navigating
    /// to Home always shows the overview.
    OpenHomeSection {
        section: Option<HomeSection>,
    },
    /// Show what the path of an address names, with its fragment if it has
    /// one. For shells with addresses: send after `Init` and whenever the
    /// address changes.
    OpenAddress {
        path: String,
    },
    /// Change who may register. Ignored unless the admin sees the current
    /// setting.
    SetRegistration {
        registration: RegistrationMode,
    },
    /// Create an invite link. Ignored unless the account is the admin's.
    CreateInvite {
        valid_days: u32,
    },
    /// Stop an invite link from working. Ignored unless the account is the
    /// admin's.
    CancelInvite {
        id: u64,
    },
    /// Put away the link just created.
    DismissInviteLink,
    /// Open a household invite link that was pasted or handed to the app.
    /// Anything else is reported in [`ViewModel::error`](crate::ViewModel).
    OpenInviteLink {
        link: String,
    },
    /// Join the household of the opened invite.
    AcceptInvite,
    /// Decline the opened invite, or put away one that does not work.
    DismissInvite,
    /// Switch to a household, or to the personal space with `None`. Saved on
    /// this device.
    SelectSpace {
        household: Option<u64>,
    },
    /// Create a household and switch to it.
    CreateHousehold {
        name: String,
    },
    /// Ask to leave the current household. [`ConfirmHousehold`](Self::ConfirmHousehold)
    /// does it.
    LeaveHousehold,
    /// Ask to remove a member from the current household; owners only.
    RemoveMember {
        user: UserId,
    },
    /// Go ahead with what is being asked.
    ConfirmHousehold,
    DismissConfirm,
    /// Create an invite link into the current household; owners only.
    CreateHouseholdInvite {
        valid_days: u32,
    },
    CancelHouseholdInvite {
        id: u64,
    },
    /// Put away the household link just created.
    DismissHouseholdInviteLink,
    /// Add a task to the current space. Works without a connection; the task
    /// is sent when there is one. A task that cannot be made is reported in
    /// [`ViewModel::error`](crate::ViewModel).
    AddTask {
        title: String,
        #[serde(default)]
        note: Option<String>,
        /// `YYYY-MM-DD`.
        #[serde(default)]
        due: Option<String>,
        /// A member of the current household. Never for a personal task.
        #[serde(default)]
        assignee: Option<UserId>,
    },
    /// Tick a task off, or back to open. `id` is a
    /// [`TaskRow::id`](crate::TaskRow).
    SetTaskDone {
        id: String,
        done: bool,
    },
    /// Add a contact to the current space. Works without a connection. A
    /// contact that cannot be saved is reported in
    /// [`ViewModel::error`](crate::ViewModel); an empty field is no value.
    AddContact {
        name: String,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        phone: Option<String>,
        #[serde(default)]
        email: Option<String>,
        #[serde(default)]
        note: Option<String>,
    },
    /// Replace every field of a contact. `id` is a
    /// [`ContactRow::id`](crate::ContactRow).
    EditContact {
        id: String,
        name: String,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        phone: Option<String>,
        #[serde(default)]
        email: Option<String>,
        #[serde(default)]
        note: Option<String>,
    },
    DeleteContact {
        id: String,
    },
    /// Filter the contact list; empty shows every contact.
    SetContactSearch {
        query: String,
    },
    /// Add an item to the current space's inventory. Works without a
    /// connection. An item that cannot be saved is reported in
    /// [`ViewModel::error`](crate::ViewModel); an empty place or note is no
    /// value. `quantity` is 1 or more.
    AddItem {
        name: String,
        #[serde(default)]
        place: Option<String>,
        quantity: u32,
        #[serde(default)]
        note: Option<String>,
    },
    /// Replace every field of an item. `id` is an
    /// [`InventoryRow::id`](crate::InventoryRow).
    EditItem {
        id: String,
        name: String,
        #[serde(default)]
        place: Option<String>,
        quantity: u32,
        #[serde(default)]
        note: Option<String>,
    },
    DeleteItem {
        id: String,
    },
    /// Filter the inventory; every word has to be found in an item's name,
    /// place or note. Empty shows every item.
    SetInventorySearch {
        query: String,
    },
    /// Add a note to the current space. Works without a connection. A note
    /// with neither title nor text is not saved and is reported in
    /// [`ViewModel::error`](crate::ViewModel).
    AddNote {
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        text: Option<String>,
    },
    /// Replace the title and text of a note. `id` is a
    /// [`NoteRow::id`](crate::NoteRow).
    EditNote {
        id: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        text: Option<String>,
    },
    DeleteNote {
        id: String,
    },
    /// Show only notes with this word in the title or text; empty shows all.
    SetNoteSearch {
        query: String,
    },
    /// Add a recurring task to the current space. It is due at once, and
    /// again `every_days` days after each check. Works without a connection.
    AddRoutine {
        title: String,
        #[serde(default)]
        note: Option<String>,
        kind: RepeatKind,
        /// From 1 to 365.
        every_days: u16,
    },
    /// Check a recurring task off for today. `id` is a
    /// [`RoutineRow::id`](crate::RoutineRow).
    CheckRoutine {
        id: String,
    },
    /// Take back the last check of a recurring task.
    UncheckRoutine {
        id: String,
    },
    /// Change a recurring task's text, kind and interval.
    UpdateRoutine {
        id: String,
        title: String,
        #[serde(default)]
        note: Option<String>,
        kind: RepeatKind,
        every_days: u16,
    },
    /// Delete a task, recurring or not, for everyone who sees it.
    DeleteTask {
        id: String,
    },
    /// Limit the recurring tasks listed to one kind, or with `None` show all.
    SetRoutineFilter {
        kind: Option<RepeatKind>,
    },
    /// Add a calendar entry. `household` is the household it belongs to, or
    /// `None` for a personal one; it cannot be changed later. Works without a
    /// connection. An entry that cannot be made is reported in
    /// [`ViewModel::error`](crate::ViewModel).
    AddEntry {
        #[serde(default)]
        household: Option<u64>,
        title: String,
        /// A [`ColorChoice::id`](crate::ColorChoice).
        color: String,
        /// `YYYY-MM-DD`.
        day: String,
    },
    /// Change an entry's title, colour and day. `id` is an
    /// [`EntryRow::id`](crate::EntryRow).
    EditEntry {
        id: String,
        title: String,
        color: String,
        day: String,
    },
    DeleteEntry {
        id: String,
    },
    /// Show another month: `-1` the one before, `1` the next.
    CalendarMonth {
        delta: i32,
    },
    /// Show the current month and select today.
    CalendarToday,
    /// List a day's entries; selecting the selected day again puts it away.
    /// `day` is a [`DayCell::day`](crate::DayCell).
    SelectDay {
        day: String,
    },
    SetAppearance {
        appearance: Appearance,
    },
    /// The device's preferred languages as BCP 47 tags, most preferred first.
    /// Send at startup, before `Init`, and whenever they change.
    SetDeviceLanguages {
        languages: Vec<String>,
    },
    /// How the device writes dates and numbers, and its distance from UTC.
    /// Send at startup, before `Init`, and whenever either changes.
    SetDeviceRegion {
        /// A BCP 47 tag such as `de-AT`.
        locale: String,
        utc_offset_minutes: i32,
    },
    /// Choose a language or region setting, or follow the device with `None`.
    /// Saved to the account.
    SetRegion {
        setting: RegionSetting,
        value: Option<String>,
    },
    /// Move on in the wizard where nothing needs saving: from the welcome,
    /// region, picture and success screens. The other steps move on when
    /// [`SaveProfile`](Self::SaveProfile) succeeds.
    OnboardingNext,
    OnboardingBack,
    /// Leave an optional step as it is.
    OnboardingSkip,
    /// Save details entered in the wizard or on the profile page. A form sends
    /// the fields it has; an empty one removes that detail.
    SaveProfile {
        #[serde(default)]
        handle: Option<String>,
        #[serde(default)]
        first_name: Option<String>,
        #[serde(default)]
        middle_name: Option<String>,
        #[serde(default)]
        surname: Option<String>,
        /// `YYYY-MM-DD`.
        #[serde(default)]
        birthday: Option<String>,
    },
    /// Use a file as the profile picture.
    UploadPicture {
        /// The file in standard base64.
        data: String,
    },
    RemovePicture,
}
