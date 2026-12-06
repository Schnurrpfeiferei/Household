//! Mirrors of the core's types, so that the core never depends on UniFFI. The
//! conversions are exhaustive: a new field or variant in the core fails to
//! compile here.
//!
//! Names avoid clashes with Android's `ViewModel` and Swift's keywords.

use app_core as core;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use crate::{
    CalendarView, ContactsView, InventoryView, JoinView, NotesView, OnboardingView, ProfileView,
    RegionSetting, SpacesView, TasksView,
};

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum Connection {
    LoggedOut,
    SigningIn,
    Connecting,
    Online,
    Reconnecting { attempt: u32 },
    Offline,
    UpdateRequired,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct UserRow {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChannelRow {
    pub id: u64,
    pub name: String,
    pub selected: bool,
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum Delivery {
    Sent,
    Sending,
    Failed,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MessageRow {
    /// Stable identity for list diffing.
    pub key: String,
    pub author: String,
    pub text: String,
    pub sent_at_ms: u64,
    pub mine: bool,
    pub status: Delivery,
    pub seq: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum Destination {
    Today,
    Kitchen,
    Money,
    Home,
    Settings,
    Profile,
    Appearance,
    Household,
    About,
}

/// A page of the Home area.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum HomeSection {
    Tasks,
    Contacts,
    Inventory,
    Notes,
    Routines,
    Calendar,
}

/// One entry of the Home overview.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HomeEntry {
    pub section: HomeSection,
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum Appearance {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum Language {
    En,
    De,
    Es,
    Fr,
    It,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HouseholdSnapshot {
    pub connection: Connection,
    pub destination: Destination,
    /// The open page of the Home area; `None` shows the overview.
    pub home_section: Option<HomeSection>,
    /// What the Home overview lists.
    pub home_overview: Vec<HomeEntry>,
    /// The categories of the settings menu, in order. Each has a way back to
    /// the menu.
    pub settings_menu: Vec<Destination>,
    pub appearance: Appearance,
    /// Every text is in this language.
    pub language: Language,
    /// Numbers and dates are written for this locale.
    pub format_locale: String,
    /// Show that the profile is loading instead of the app.
    pub awaiting_profile: bool,
    /// The wizard, shown instead of the app while present.
    pub onboarding: Option<OnboardingView>,
    pub profile: Option<ProfileView>,
    /// Present while somebody is signed in.
    pub spaces: Option<SpacesView>,
    /// Present while somebody is signed in, with or without a connection.
    pub tasks: Option<TasksView>,
    /// Present while somebody is signed in, with or without a connection.
    pub contacts: Option<ContactsView>,
    /// The search the contact list is filtered by.
    pub contact_query: String,
    /// Present while somebody is signed in, with or without a connection.
    pub inventory: Option<InventoryView>,
    /// The search the inventory is filtered by.
    pub item_query: String,
    /// Present while somebody is signed in, with or without a connection.
    pub notes: Option<NotesView>,
    /// Present while somebody is signed in, with or without a connection.
    pub calendar: Option<CalendarView>,
    /// A household invite, shown instead of the app while present.
    pub join: Option<JoinView>,
    /// The connection state in words.
    pub status: String,
    pub me: Option<UserRow>,
    pub last_email: String,
    pub channels: Vec<ChannelRow>,
    pub selected_channel: Option<u64>,
    /// A window onto the selected channel, so that long histories do not
    /// cross the FFI boundary on every change.
    pub messages: Vec<MessageRow>,
    pub has_older: bool,
    pub has_newer: bool,
    pub loading: bool,
    pub draft: String,
    /// Overwrite the text field only when this changes.
    pub draft_revision: u64,
    pub error: Option<String>,
    pub info: Option<String>,
    /// The news of a changed password, for under the password form.
    pub password_info: Option<String>,
    pub changing_password: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum HouseholdEvent {
    Start,
    Login {
        email: String,
        password: String,
    },
    Register {
        email: String,
        password: String,
    },
    Logout,
    ChangePassword {
        current_password: String,
        new_password: String,
    },
    SelectChannel {
        channel: u64,
    },
    SetDraft {
        text: String,
    },
    SendMessage {
        channel: u64,
        text: String,
    },
    RetryMessage {
        key: String,
    },
    DiscardMessage {
        key: String,
    },
    LoadOlder,
    SetWindow {
        skip_newest: u32,
        limit: u32,
    },
    Foreground,
    Background,
    DismissError,
    Navigate {
        to: Destination,
    },
    /// Open a page of the Home area, or its overview with `None`.
    OpenHomeSection {
        section: Option<HomeSection>,
    },
    /// Adds a task to the current space. Works without a connection.
    AddTask {
        title: String,
        note: Option<String>,
        /// `YYYY-MM-DD`.
        due: Option<String>,
        /// A member of the current household.
        assignee: Option<u64>,
    },
    /// `id` is a task row's id.
    SetTaskDone {
        id: String,
        done: bool,
    },
    /// Adds a contact to the current space. Works without a connection.
    AddContact {
        name: String,
        role: Option<String>,
        phone: Option<String>,
        email: Option<String>,
        note: Option<String>,
    },
    /// Replaces every field of a contact; `id` is a contact row's id.
    EditContact {
        id: String,
        name: String,
        role: Option<String>,
        phone: Option<String>,
        email: Option<String>,
        note: Option<String>,
    },
    DeleteContact {
        id: String,
    },
    SetContactSearch {
        query: String,
    },
    /// Adds an item to the current space's inventory. Works without a
    /// connection. `quantity` is 1 or more.
    AddItem {
        name: String,
        place: Option<String>,
        quantity: u32,
        note: Option<String>,
    },
    /// Replaces every field of an item; `id` is an inventory row's id.
    EditItem {
        id: String,
        name: String,
        place: Option<String>,
        quantity: u32,
        note: Option<String>,
    },
    DeleteItem {
        id: String,
    },
    /// Every typed word has to be found in an item's name, place or note.
    SetInventorySearch {
        query: String,
    },
    /// Adds a note to the current space. Works without a connection.
    AddNote {
        title: Option<String>,
        text: Option<String>,
    },
    /// `id` is a note row's id.
    EditNote {
        id: String,
        title: Option<String>,
        text: Option<String>,
    },
    DeleteNote {
        id: String,
    },
    SetNoteSearch {
        query: String,
    },
    /// Adds a recurring task to the current space. Works without a connection.
    AddRoutine {
        title: String,
        note: Option<String>,
        kind: crate::RepeatKind,
        /// From 1 to 365.
        every_days: u16,
    },
    /// `id` is a routine row's id. Checks it off for today.
    CheckRoutine {
        id: String,
    },
    UncheckRoutine {
        id: String,
    },
    UpdateRoutine {
        id: String,
        title: String,
        note: Option<String>,
        kind: crate::RepeatKind,
        every_days: u16,
    },
    /// Deletes a task of either sort.
    DeleteTask {
        id: String,
    },
    SetRoutineFilter {
        kind: Option<crate::RepeatKind>,
    },
    /// Adds a calendar entry. `household` is `None` for a personal one.
    AddEntry {
        household: Option<u64>,
        title: String,
        /// A colour choice's id.
        color: String,
        /// `YYYY-MM-DD`.
        day: String,
    },
    /// `id` is an entry row's id.
    EditEntry {
        id: String,
        title: String,
        color: String,
        day: String,
    },
    DeleteEntry {
        id: String,
    },
    /// `-1` the month before, `1` the next.
    CalendarMonth {
        delta: i32,
    },
    CalendarToday,
    /// `day` is a day cell's `day`.
    SelectDay {
        day: String,
    },
    SetAppearance {
        appearance: Appearance,
    },
    /// BCP 47 tags, most preferred first. Send before `Start` and on change.
    DeviceLanguages {
        languages: Vec<String>,
    },
    /// How the device writes dates and numbers, and its distance from UTC.
    /// Send before `Start` and on change.
    DeviceRegion {
        locale: String,
        utc_offset_minutes: i32,
    },
    /// `None` follows the device.
    SetRegion {
        setting: RegionSetting,
        value: Option<String>,
    },
    OnboardingNext,
    OnboardingBack,
    OnboardingSkip,
    /// A form sends the fields it has; an empty one removes that detail.
    SaveProfile {
        handle: Option<String>,
        first_name: Option<String>,
        middle_name: Option<String>,
        surname: Option<String>,
        /// `YYYY-MM-DD`.
        birthday: Option<String>,
    },
    UploadPicture {
        file: Vec<u8>,
    },
    RemovePicture,
    /// A household invite link that was pasted or opened the app.
    OpenInviteLink {
        link: String,
    },
    AcceptInvite,
    DismissInvite,
    /// `None` is the personal space.
    SelectSpace {
        household: Option<u64>,
    },
    CreateHousehold {
        name: String,
    },
    /// Asks first; `ConfirmHousehold` goes ahead.
    LeaveHousehold,
    RemoveMember {
        user: u64,
    },
    ConfirmHousehold,
    DismissConfirm,
    CreateHouseholdInvite {
        valid_days: u32,
    },
    CancelHouseholdInvite {
        id: u64,
    },
    DismissHouseholdInviteLink,
}

impl HouseholdEvent {
    /// `None` if a message key is not one the core produced.
    pub(crate) fn into_core(self) -> Option<core::Event> {
        use core::{ChannelId, Event};
        Some(match self {
            Self::Start => Event::Init,
            Self::Login { email, password } => Event::Login { email, password },
            Self::Register { email, password } => Event::Register { email, password },
            Self::Logout => Event::Logout,
            Self::ChangePassword {
                current_password,
                new_password,
            } => Event::ChangePassword {
                current_password,
                new_password,
            },
            Self::SelectChannel { channel } => Event::SelectChannel {
                channel: ChannelId(channel),
            },
            Self::SetDraft { text } => Event::SetDraft { text },
            Self::SendMessage { channel, text } => Event::SendMessage {
                channel: ChannelId(channel),
                text,
            },
            Self::RetryMessage { key } => Event::RetryMessage {
                nonce: key.parse().ok()?,
            },
            Self::DiscardMessage { key } => Event::DiscardMessage {
                nonce: key.parse().ok()?,
            },
            Self::LoadOlder => Event::LoadOlder,
            Self::SetWindow { skip_newest, limit } => Event::SetWindow { skip_newest, limit },
            Self::Foreground => Event::Foreground,
            Self::Background => Event::Background,
            Self::DismissError => Event::DismissError,
            Self::Navigate { to } => Event::Navigate { to: to.into() },
            Self::OpenHomeSection { section } => Event::OpenHomeSection {
                section: section.map(Into::into),
            },
            Self::AddTask {
                title,
                note,
                due,
                assignee,
            } => Event::AddTask {
                title,
                note,
                due,
                assignee: assignee.map(app_core::UserId),
            },
            Self::SetTaskDone { id, done } => Event::SetTaskDone { id, done },
            Self::AddContact {
                name,
                role,
                phone,
                email,
                note,
            } => Event::AddContact {
                name,
                role,
                phone,
                email,
                note,
            },
            Self::EditContact {
                id,
                name,
                role,
                phone,
                email,
                note,
            } => Event::EditContact {
                id,
                name,
                role,
                phone,
                email,
                note,
            },
            Self::DeleteContact { id } => Event::DeleteContact { id },
            Self::SetContactSearch { query } => Event::SetContactSearch { query },
            Self::AddItem {
                name,
                place,
                quantity,
                note,
            } => Event::AddItem {
                name,
                place,
                quantity,
                note,
            },
            Self::EditItem {
                id,
                name,
                place,
                quantity,
                note,
            } => Event::EditItem {
                id,
                name,
                place,
                quantity,
                note,
            },
            Self::DeleteItem { id } => Event::DeleteItem { id },
            Self::SetInventorySearch { query } => Event::SetInventorySearch { query },
            Self::AddNote { title, text } => Event::AddNote { title, text },
            Self::EditNote { id, title, text } => Event::EditNote { id, title, text },
            Self::DeleteNote { id } => Event::DeleteNote { id },
            Self::SetNoteSearch { query } => Event::SetNoteSearch { query },
            Self::AddRoutine {
                title,
                note,
                kind,
                every_days,
            } => Event::AddRoutine {
                title,
                note,
                kind: kind.into(),
                every_days,
            },
            Self::CheckRoutine { id } => Event::CheckRoutine { id },
            Self::UncheckRoutine { id } => Event::UncheckRoutine { id },
            Self::UpdateRoutine {
                id,
                title,
                note,
                kind,
                every_days,
            } => Event::UpdateRoutine {
                id,
                title,
                note,
                kind: kind.into(),
                every_days,
            },
            Self::DeleteTask { id } => Event::DeleteTask { id },
            Self::SetRoutineFilter { kind } => Event::SetRoutineFilter {
                kind: kind.map(Into::into),
            },
            Self::AddEntry {
                household,
                title,
                color,
                day,
            } => Event::AddEntry {
                household,
                title,
                color,
                day,
            },
            Self::EditEntry {
                id,
                title,
                color,
                day,
            } => Event::EditEntry {
                id,
                title,
                color,
                day,
            },
            Self::DeleteEntry { id } => Event::DeleteEntry { id },
            Self::CalendarMonth { delta } => Event::CalendarMonth { delta },
            Self::CalendarToday => Event::CalendarToday,
            Self::SelectDay { day } => Event::SelectDay { day },
            Self::SetAppearance { appearance } => Event::SetAppearance {
                appearance: appearance.into(),
            },
            Self::DeviceLanguages { languages } => Event::SetDeviceLanguages { languages },
            Self::DeviceRegion {
                locale,
                utc_offset_minutes,
            } => Event::SetDeviceRegion {
                locale,
                utc_offset_minutes,
            },
            Self::SetRegion { setting, value } => Event::SetRegion {
                setting: setting.into(),
                value,
            },
            Self::OnboardingNext => Event::OnboardingNext,
            Self::OnboardingBack => Event::OnboardingBack,
            Self::OnboardingSkip => Event::OnboardingSkip,
            Self::SaveProfile {
                handle,
                first_name,
                middle_name,
                surname,
                birthday,
            } => Event::SaveProfile {
                handle,
                first_name,
                middle_name,
                surname,
                birthday,
            },
            Self::UploadPicture { file } => Event::UploadPicture {
                data: BASE64.encode(file),
            },
            Self::RemovePicture => Event::RemovePicture,
            Self::OpenInviteLink { link } => Event::OpenInviteLink { link },
            Self::AcceptInvite => Event::AcceptInvite,
            Self::DismissInvite => Event::DismissInvite,
            Self::SelectSpace { household } => Event::SelectSpace { household },
            Self::CreateHousehold { name } => Event::CreateHousehold { name },
            Self::LeaveHousehold => Event::LeaveHousehold,
            Self::RemoveMember { user } => Event::RemoveMember {
                user: core::UserId(user),
            },
            Self::ConfirmHousehold => Event::ConfirmHousehold,
            Self::DismissConfirm => Event::DismissConfirm,
            Self::CreateHouseholdInvite { valid_days } => {
                Event::CreateHouseholdInvite { valid_days }
            }
            Self::CancelHouseholdInvite { id } => Event::CancelHouseholdInvite { id },
            Self::DismissHouseholdInviteLink => Event::DismissHouseholdInviteLink,
        })
    }
}

impl From<core::ConnectionState> for Connection {
    fn from(state: core::ConnectionState) -> Self {
        use core::ConnectionState as S;
        match state {
            S::LoggedOut => Self::LoggedOut,
            S::SigningIn => Self::SigningIn,
            S::Connecting => Self::Connecting,
            S::Online => Self::Online,
            S::Reconnecting { attempt } => Self::Reconnecting { attempt },
            S::Offline => Self::Offline,
            S::UpdateRequired => Self::UpdateRequired,
        }
    }
}

impl From<core::DeliveryStatus> for Delivery {
    fn from(status: core::DeliveryStatus) -> Self {
        use core::DeliveryStatus as S;
        match status {
            S::Sent => Self::Sent,
            S::Sending => Self::Sending,
            S::Failed => Self::Failed,
        }
    }
}

impl From<core::HomeSection> for HomeSection {
    fn from(value: core::HomeSection) -> Self {
        match value {
            core::HomeSection::Tasks => Self::Tasks,
            core::HomeSection::Contacts => Self::Contacts,
            core::HomeSection::Inventory => Self::Inventory,
            core::HomeSection::Notes => Self::Notes,
            core::HomeSection::Routines => Self::Routines,
            core::HomeSection::Calendar => Self::Calendar,
        }
    }
}

impl From<HomeSection> for core::HomeSection {
    fn from(value: HomeSection) -> Self {
        match value {
            HomeSection::Tasks => Self::Tasks,
            HomeSection::Contacts => Self::Contacts,
            HomeSection::Inventory => Self::Inventory,
            HomeSection::Notes => Self::Notes,
            HomeSection::Routines => Self::Routines,
            HomeSection::Calendar => Self::Calendar,
        }
    }
}

impl From<core::HomeEntry> for HomeEntry {
    fn from(value: core::HomeEntry) -> Self {
        Self {
            section: value.section.into(),
            count: value.count,
        }
    }
}

impl From<core::Destination> for Destination {
    fn from(value: core::Destination) -> Self {
        match value {
            core::Destination::Today => Self::Today,
            core::Destination::Kitchen => Self::Kitchen,
            core::Destination::Money => Self::Money,
            core::Destination::Home => Self::Home,
            core::Destination::Settings => Self::Settings,
            core::Destination::Profile => Self::Profile,
            core::Destination::Appearance => Self::Appearance,
            core::Destination::Household => Self::Household,
            core::Destination::About => Self::About,
            // The admin page exists only on the web. The mobile apps never
            // navigate to it, so they have no name for it.
            core::Destination::Admin => Self::Settings,
        }
    }
}

impl From<Destination> for core::Destination {
    fn from(value: Destination) -> Self {
        match value {
            Destination::Today => Self::Today,
            Destination::Kitchen => Self::Kitchen,
            Destination::Money => Self::Money,
            Destination::Home => Self::Home,
            Destination::Settings => Self::Settings,
            Destination::Profile => Self::Profile,
            Destination::Appearance => Self::Appearance,
            Destination::Household => Self::Household,
            Destination::About => Self::About,
        }
    }
}

impl From<core::Appearance> for Appearance {
    fn from(value: core::Appearance) -> Self {
        match value {
            core::Appearance::System => Self::System,
            core::Appearance::Light => Self::Light,
            core::Appearance::Dark => Self::Dark,
        }
    }
}

impl From<Appearance> for core::Appearance {
    fn from(value: Appearance) -> Self {
        match value {
            Appearance::System => Self::System,
            Appearance::Light => Self::Light,
            Appearance::Dark => Self::Dark,
        }
    }
}

impl From<core::Language> for Language {
    fn from(value: core::Language) -> Self {
        match value {
            core::Language::En => Self::En,
            core::Language::De => Self::De,
            core::Language::Es => Self::Es,
            core::Language::Fr => Self::Fr,
            core::Language::It => Self::It,
        }
    }
}

impl From<Language> for core::Language {
    fn from(value: Language) -> Self {
        match value {
            Language::En => Self::En,
            Language::De => Self::De,
            Language::Es => Self::Es,
            Language::Fr => Self::Fr,
            Language::It => Self::It,
        }
    }
}

impl From<core::ViewModel> for HouseholdSnapshot {
    fn from(vm: core::ViewModel) -> Self {
        let core::ViewModel {
            connection,
            destination,
            home_section,
            home_overview,
            settings_menu,
            // Addresses and the admin page exist only on the web.
            not_found: _,
            address: _,
            invite: _,
            admin: _,
            appearance,
            language,
            format_locale,
            awaiting_profile,
            onboarding,
            profile,
            spaces,
            tasks,
            contacts,
            contact_query,
            inventory,
            item_query,
            notes,
            calendar,
            join,
            status,
            me,
            last_email,
            channels,
            selected_channel,
            messages,
            has_older,
            has_newer,
            loading,
            draft,
            draft_revision,
            error,
            info,
            password_info,
            changing_password,
        } = vm;
        Self {
            connection: connection.into(),
            destination: destination.into(),
            home_section: home_section.map(Into::into),
            home_overview: home_overview.into_iter().map(Into::into).collect(),
            // The server's settings exist only on the web.
            settings_menu: settings_menu
                .into_iter()
                .filter(|to| *to != core::Destination::Admin)
                .map(Into::into)
                .collect(),
            appearance: appearance.into(),
            language: language.into(),
            format_locale,
            awaiting_profile,
            onboarding: onboarding.map(Into::into),
            profile: profile.map(Into::into),
            spaces: spaces.map(Into::into),
            tasks: tasks.map(Into::into),
            contacts: contacts.map(Into::into),
            contact_query,
            inventory: inventory.map(Into::into),
            item_query,
            notes: notes.map(Into::into),
            calendar: calendar.map(Into::into),
            join: join.map(Into::into),
            status,
            me: me.map(|core::UserRow { id, name }| UserRow { id: id.0, name }),
            last_email,
            channels: channels
                .into_iter()
                .map(
                    |core::ChannelRow {
                         id,
                         name,
                         selected,
                         unread,
                     }| ChannelRow {
                        id: id.0,
                        name,
                        selected,
                        unread,
                    },
                )
                .collect(),
            selected_channel: selected_channel.map(|id| id.0),
            messages: messages
                .into_iter()
                .map(
                    |core::MessageRow {
                         key,
                         author,
                         text,
                         sent_at_ms,
                         mine,
                         status,
                         seq,
                     }| MessageRow {
                        key,
                        author,
                        text,
                        sent_at_ms,
                        mine,
                        status: status.into(),
                        seq,
                    },
                )
                .collect(),
            has_older,
            has_newer,
            loading,
            draft,
            draft_revision,
            error,
            info,
            password_info,
            changing_password,
        }
    }
}
