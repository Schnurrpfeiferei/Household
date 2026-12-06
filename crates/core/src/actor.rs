//! The single task that owns all state. Everything that happens, whether user
//! input or finished I/O, arrives as a [`Msg`] and is handled in order, so
//! there are no locks around the state and no races between handlers.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use futures::StreamExt;
use i18n::{Language, Texts};
use platform::{Http, HttpRequest, Method, UnboundedReceiver, UnboundedSender};
use protocol::calendar::{CalendarEntry, CalendarResponse};
use protocol::contact::{Contact, ContactFields, ContactsResponse};
use protocol::household::InvitePreview;
use protocol::inventory::{Item, ItemFields, ItemsResponse};
use protocol::note::{Note, NotesResponse};
use protocol::profile::{self as wire, Picture, Profile, ProfileUpdate};
use protocol::rest::{
    self, ChangePasswordRequest, ChannelsResponse, CheckInviteRequest, CreateInviteRequest,
    CreatedInvite, HistoryResponse, InvitesResponse, LoginRequest, LoginResponse, RegisterRequest,
    RegistrationMode, SendRequest, ServerSettings, SessionResponse,
};
use protocol::task::{Task, TasksResponse};
use protocol::{ApiError, ChannelId, ErrorCode, MAX_MESSAGE_CHARS, Sequenced, Uuid};
use serde::de::DeserializeOwned;

use crate::admin::Admin;
use crate::calendar::{Calendar, Entered as EntryEntered};
use crate::contacts::Contacts;
use crate::households::{Confirm, Households, JOIN_ADDRESS, Offer};
use crate::inventory::Inventory;
use crate::invite::{self, INVITE_ADDRESS, LinkState};
use crate::navigation::Navigation;
use crate::notes::Notes;
use crate::notice::{Notice, Reason};
use crate::profile::{self, Device, Entered, Problem, Problems, ProfileState};
use crate::state::{Chat, Delivery, History, MAX_WINDOW, Pending, SENDING_DELAY_MS};
use crate::tasks::{Entered as TaskEntered, Tasks};
use crate::view::{
    Appearance, ConnectionState, Destination, HomeEntry, HomeSection, OnboardingStep,
    RegionSetting, ViewModel,
};
use crate::{Config, Deps, Event, Observer, backoff};
use protocol::task::NewRepeat;

mod calendar;
mod contacts;
mod households;
mod inventory;
mod notes;
mod tasks;

const TOKEN_KEY: &str = "session_token";
const EMAIL_KEY: &str = "last_email";
const CHANNEL_KEY: &str = "selected_channel";
const APPEARANCE_KEY: &str = "appearance";
/// The account's language as last seen, so that the app starts in it.
const LANGUAGE_KEY: &str = "language";
/// The saved value of [`LANGUAGE_KEY`] that follows the device.
const DEVICE_LANGUAGE: &str = "system";
/// Present once the signed-in account's profile was seen complete.
const COMPLETE_KEY: &str = "profile_complete";

/// A failed REST call.
pub(crate) enum Failure {
    Unauthorized,
    Other(Reason),
}

pub(crate) enum Msg {
    Event(Event),
    Subscribe(Arc<dyn Observer>),
    Shutdown,
    Tick,
    /// Only makes the view build again.
    Refresh,
    LoggedIn {
        session: u64,
        result: Result<LoginResponse, Failure>,
    },
    PasswordChanged {
        session: u64,
        result: Result<(), Failure>,
    },
    /// The answer to a sign-out request, which nobody waits for.
    SignedOut,
    SettingsLoaded {
        session: u64,
        result: Result<ServerSettings, Failure>,
    },
    SettingsSaved {
        session: u64,
        result: Result<ServerSettings, Failure>,
    },
    InviteChecked {
        token: String,
        result: Result<(), Failure>,
    },
    OfferChecked {
        token: String,
        result: Result<InvitePreview, Failure>,
    },
    Households {
        session: u64,
        reply: households::Reply,
    },
    InvitesLoaded {
        session: u64,
        /// [`Invites::writes`](crate::invite::Invites) when the request was
        /// sent.
        writes: u64,
        result: Result<InvitesResponse, Failure>,
    },
    InviteCreated {
        session: u64,
        result: Result<CreatedInvite, Failure>,
    },
    InviteCancelled {
        session: u64,
        id: u64,
        result: Result<(), Failure>,
    },
    /// The server answered a check of the session: when connecting, and at
    /// every tick after.
    Connected {
        generation: u64,
        result: Result<SessionResponse, Failure>,
    },
    /// The server answered a send.
    MessageSent {
        session: u64,
        nonce: Uuid,
        result: Result<Sequenced, Failure>,
    },
    ProfileLoaded {
        session: u64,
        /// [`ProfileState::writes`] when the request was sent.
        writes: u64,
        result: Result<Profile, Failure>,
    },
    ProfileSaved {
        session: u64,
        /// The wizard step the details were entered on.
        step: Option<OnboardingStep>,
        sent: ProfileUpdate,
        result: Result<Profile, Failure>,
    },
    RegionSaved {
        session: u64,
        result: Result<Profile, Failure>,
    },
    PictureLoaded {
        session: u64,
        version: u64,
        result: Result<Picture, Failure>,
    },
    PictureSaved {
        session: u64,
        /// The file that was sent; `None` for a removal.
        file: Option<Vec<u8>>,
        result: Result<Profile, Failure>,
    },
    TaskSent {
        session: u64,
        result: Result<Task, Failure>,
    },
    ContactSent {
        session: u64,
        result: Result<Contact, Failure>,
    },
    ContactsFetched {
        session: u64,
        result: Result<ContactsResponse, Failure>,
    },
    ItemSent {
        session: u64,
        result: Result<Item, Failure>,
    },
    ItemsFetched {
        session: u64,
        result: Result<ItemsResponse, Failure>,
    },
    TasksFetched {
        session: u64,
        result: Result<TasksResponse, Failure>,
    },
    NoteSent {
        session: u64,
        result: Result<Note, Failure>,
    },
    NotesFetched {
        session: u64,
        result: Result<NotesResponse, Failure>,
    },
    EntrySent {
        session: u64,
        result: Result<CalendarEntry, Failure>,
    },
    CalendarFetched {
        session: u64,
        result: Result<CalendarResponse, Failure>,
    },
    Channels {
        session: u64,
        result: Result<ChannelsResponse, Failure>,
    },
    History {
        session: u64,
        epoch: u64,
        channel: ChannelId,
        older: bool,
        /// Asked at a tick, to learn of messages sent since.
        poll: bool,
        result: Result<HistoryResponse, Failure>,
    },
}

pub(crate) struct Actor {
    deps: Deps,
    config: Config,
    tx: UnboundedSender<Msg>,

    view_slot: Arc<Mutex<ViewModel>>,
    published: ViewModel,
    observers: Vec<Arc<dyn Observer>>,

    chat: Chat,
    tasks: Tasks,
    contacts: Contacts,
    contact_query: String,
    inventory: Inventory,
    item_query: String,
    notes: Notes,
    calendar: Calendar,
    token: Option<String>,
    status: ConnectionState,
    error: Option<Notice>,
    info: Option<Notice>,
    changing_password: bool,
    last_email: String,
    preferred_channel: Option<ChannelId>,
    draft_revision: u64,
    /// Since when changes have waited to be sent without a break.
    waiting_since: Option<u64>,
    navigation: Navigation,
    admin: Admin,
    households: Households,
    /// The household invite waiting for an answer, signed in or not.
    offer: Option<Offer>,
    appearance: Appearance,
    /// As the shell reported it.
    device: Device,
    profile: ProfileState,
    picture_slot: Arc<Mutex<Option<Arc<[u8]>>>>,
    /// [`ViewModel`]'s picture revision, and the count it is taken from.
    picture_revision: u64,
    picture_changes: u64,
    loading_channels: bool,
    background: bool,

    /// Bumped on every sign-in and sign-out; stale REST replies are dropped.
    session: u64,
    /// Bumped on every connection attempt; stale replies are dropped.
    generation: u64,
    /// The server has accepted the session since the last attempt.
    ready: bool,
    attempt: u32,
}

impl Actor {
    pub fn new(
        deps: Deps,
        config: Config,
        tx: UnboundedSender<Msg>,
        view_slot: Arc<Mutex<ViewModel>>,
        picture_slot: Arc<Mutex<Option<Arc<[u8]>>>>,
    ) -> Self {
        let mut actor = Self {
            deps,
            config,
            tx,
            view_slot,
            published: ViewModel::default(),
            observers: Vec::new(),
            chat: Chat::default(),
            tasks: Tasks::default(),
            contacts: Contacts::default(),
            contact_query: String::new(),
            inventory: Inventory::default(),
            item_query: String::new(),
            notes: Notes::default(),
            calendar: Calendar::default(),
            token: None,
            status: ConnectionState::LoggedOut,
            error: None,
            info: None,
            changing_password: false,
            last_email: String::new(),
            preferred_channel: None,
            draft_revision: 0,
            waiting_since: None,
            navigation: Navigation::default(),
            admin: Admin::default(),
            households: Households::default(),
            offer: None,
            appearance: Appearance::default(),
            device: Device::default(),
            profile: ProfileState::default(),
            picture_slot,
            picture_revision: 0,
            picture_changes: 0,
            loading_channels: false,
            background: false,
            session: 0,
            generation: 0,
            ready: false,
            attempt: 0,
        };
        // The very first snapshot already has its texts.
        actor.publish();
        actor
    }

    pub async fn run(mut self, mut rx: UnboundedReceiver<Msg>) {
        self.start_ticker();
        while let Some(msg) = rx.next().await {
            match msg {
                Msg::Shutdown => break,
                Msg::Subscribe(observer) => {
                    observer.changed(self.published.clone());
                    self.observers.push(observer);
                }
                msg => self.handle(msg).await,
            }
            self.publish();
        }
    }

    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Event(event) => self.event(event).await,
            Msg::Tick => self.tick(),
            Msg::Refresh => {}
            Msg::LoggedIn { session, result } if session == self.session => {
                self.logged_in(result).await;
            }
            Msg::PasswordChanged { session, result } if session == self.session => {
                self.password_changed(result).await;
            }
            Msg::Connected { generation, result } if generation == self.generation => {
                self.connected(result).await;
            }
            Msg::MessageSent {
                session,
                nonce,
                result,
            } if session == self.session => self.message_sent(nonce, result).await,
            Msg::SettingsLoaded { session, result } if session == self.session => {
                self.settings_loaded(result).await;
            }
            Msg::SettingsSaved { session, result } if session == self.session => {
                self.settings_saved(result).await;
            }
            Msg::InviteChecked { token, result } => self.invite_checked(&token, result),
            Msg::OfferChecked { token, result } => self.offer_checked(&token, result),
            Msg::Households { session, reply } if session == self.session => {
                self.household_reply(reply).await;
            }
            Msg::InvitesLoaded {
                session,
                writes,
                result,
            } if session == self.session => self.invites_loaded(writes, result).await,
            Msg::InviteCreated { session, result } if session == self.session => {
                self.invite_created(result).await;
            }
            Msg::InviteCancelled {
                session,
                id,
                result,
            } if session == self.session => self.invite_cancelled(id, result).await,
            Msg::ProfileLoaded {
                session,
                writes,
                result,
            } if session == self.session => self.profile_loaded(writes, result).await,
            Msg::ProfileSaved {
                session,
                step,
                sent,
                result,
            } if session == self.session => self.profile_saved(step, sent, result).await,
            Msg::RegionSaved { session, result } if session == self.session => {
                self.region_saved(result).await;
            }
            Msg::PictureLoaded {
                session,
                version,
                result,
            } if session == self.session => self.picture_loaded(version, result).await,
            Msg::PictureSaved {
                session,
                file,
                result,
            } if session == self.session => self.picture_saved(file, result).await,
            Msg::TaskSent { session, result } if session == self.session => {
                self.task_sent(result).await;
            }
            Msg::ContactSent { session, result } if session == self.session => {
                self.contact_sent(result).await;
            }
            Msg::ContactsFetched { session, result } if session == self.session => {
                self.contacts_fetched(result).await;
            }
            Msg::ItemSent { session, result } if session == self.session => {
                self.item_sent(result).await;
            }
            Msg::ItemsFetched { session, result } if session == self.session => {
                self.items_fetched(result).await;
            }
            Msg::TasksFetched { session, result } if session == self.session => {
                self.tasks_fetched(result).await;
            }
            Msg::NoteSent { session, result } if session == self.session => {
                self.note_sent(result).await;
            }
            Msg::NotesFetched { session, result } if session == self.session => {
                self.notes_fetched(result).await;
            }
            Msg::EntrySent { session, result } if session == self.session => {
                self.entry_sent(result).await;
            }
            Msg::CalendarFetched { session, result } if session == self.session => {
                self.calendar_fetched(result).await;
            }
            Msg::Channels { session, result } if session == self.session => {
                self.channels_loaded(result).await;
            }
            Msg::History {
                session,
                epoch,
                channel,
                older,
                poll,
                result,
            } if session == self.session && epoch == self.chat.epoch => {
                self.history_loaded(channel, older, poll, result).await;
            }
            // Replies that belong to an abandoned session or connection.
            _ => {}
        }
    }

    fn language(&self) -> Language {
        self.profile.language(&self.device)
    }

    /// Lets waiting changes show only after `SENDING_DELAY_MS`, so a quick
    /// send never flashes "not sent yet".
    fn gate_waiting(&mut self) {
        let queued = self.tasks.queued()
            + self.notes.queued()
            + self.calendar.queued()
            + self.contacts.queued()
            + self.inventory.queued();
        let now = self.deps.clock.now_ms();
        if queued == 0 {
            self.waiting_since = None;
        } else if self.waiting_since.is_none() {
            self.waiting_since = Some(now);
            self.show_sending_later();
        }
        let show = self
            .waiting_since
            .is_some_and(|since| now.saturating_sub(since) >= SENDING_DELAY_MS);
        self.tasks.show_waiting = show;
        self.notes.show_waiting = show;
        self.calendar.show_waiting = show;
        self.contacts.show_waiting = show;
        self.inventory.show_waiting = show;
    }

    fn publish(&mut self) {
        self.gate_waiting();
        let language = self.language();
        let texts = Texts::new(language);
        let mut vm = ViewModel {
            connection: self.status.clone(),
            admin: self.admin.view(&self.device, &texts),
            invite: self
                .navigation
                .joining
                .as_ref()
                .map(|joining| joining.view(self.token.is_some(), &texts)),
            appearance: self.appearance,
            language,
            format_locale: self.profile.format_locale(&self.device),
            awaiting_profile: self.token.is_some()
                && self.profile.saved.is_none()
                && !self.profile.known_complete,
            onboarding: self.profile.onboarding_view(),
            profile: self
                .profile
                .view(&self.device, &texts, self.picture_revision),
            status: status_text(&self.status, &texts),
            last_email: self.last_email.clone(),
            draft_revision: self.draft_revision,
            error: self.error.as_ref().map(|notice| notice.text(&texts)),
            info: self
                .info
                .as_ref()
                .filter(|notice| **notice != Notice::PasswordChanged)
                .map(|notice| notice.text(&texts)),
            password_info: self
                .info
                .as_ref()
                .filter(|notice| **notice == Notice::PasswordChanged)
                .map(|notice| notice.text(&texts)),
            spaces: self.token.is_some().then(|| {
                self.households.view(
                    self.chat.me.as_ref(),
                    &self.config.server_url,
                    &self.device,
                    &texts,
                )
            }),
            changing_password: self.changing_password,
            ..ViewModel::default()
        };
        vm.tasks = self.token.is_some().then(|| self.tasks_view(&texts));
        vm.contacts = self.token.is_some().then(|| self.contacts_view(&texts));
        vm.contact_query = self.contact_query.clone();
        vm.inventory = self.token.is_some().then(|| self.items_view(&texts));
        vm.item_query = self.item_query.clone();
        vm.notes = self.token.is_some().then(|| self.notes_view(&texts));
        vm.calendar = self.token.is_some().then(|| self.calendar_view(&texts));
        if self.token.is_some() {
            vm.home_overview = home_overview(&vm);
            vm.settings_menu = settings_menu(self.admin.is_admin == Some(true));
        }
        self.chat
            .render(self.config.page_size, self.deps.clock.now_ms(), &mut vm);
        self.navigation
            .render(self.token.is_some(), self.admin.is_admin, &mut vm);
        // The wizard comes first, and an open server invite is its own screen.
        let ready = !vm.awaiting_profile && vm.onboarding.is_none();
        if ready
            && !vm.not_found
            && vm.invite.is_none()
            && let Some(offer) = &self.offer
        {
            vm.join = Some(offer.view(self.token.is_some(), &texts));
            JOIN_ADDRESS.clone_into(&mut vm.address);
        }
        if vm == self.published {
            return;
        }
        self.published = vm.clone();
        *self
            .view_slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = vm.clone();
        for observer in &self.observers {
            observer.changed(vm.clone());
        }
    }

    // ---- events from the shell ------------------------------------------

    async fn event(&mut self, event: Event) {
        match event {
            Event::Init => self.init().await,
            Event::Login { email, password } => {
                self.authenticate(rest::LOGIN_PATH, email, password)
            }
            Event::Register { email, password } => {
                self.authenticate(rest::REGISTER_PATH, email, password);
            }
            Event::Logout => self.log_out().await,
            Event::ChangePassword {
                current_password,
                new_password,
            } => self.change_password(current_password, new_password),
            Event::SelectChannel { channel } => self.select(channel).await,
            Event::SetDraft { text } => {
                if let Some(channel) = self.chat.selected {
                    self.chat.log(channel).draft = text;
                }
            }
            Event::SendMessage { channel, text } => self.send_message(channel, &text),
            Event::RetryMessage { nonce } => self.retry(nonce),
            Event::DiscardMessage { nonce } => {
                self.chat
                    .outbox
                    .retain(|p| p.nonce != nonce || p.delivery != Delivery::Failed);
            }
            Event::LoadOlder => self.load_older(),
            Event::SetWindow { skip_newest, limit } => {
                if let Some(channel) = self.chat.selected {
                    let log = self.chat.log(channel);
                    log.skip_newest = skip_newest;
                    log.limit = limit.clamp(1, MAX_WINDOW);
                    self.fill_window(channel);
                }
            }
            Event::Foreground => {
                self.background = false;
                if self.may_connect() {
                    self.attempt = 0;
                    self.status = ConnectionState::Connecting;
                    self.connect(Duration::ZERO);
                }
                self.sync_tasks();
                self.sync_contacts();
                self.sync_items();
                self.sync_notes();
                self.sync_calendar();
            }
            Event::Background => {
                self.background = true;
                if self.may_connect() {
                    self.drop_connection();
                    self.status = ConnectionState::Offline;
                }
            }
            Event::DismissError => {
                self.error = None;
                self.info = None;
                self.households.notice = None;
            }
            Event::Navigate { to } => self.navigate(|navigation| navigation.go(to)),
            Event::OpenHomeSection { section } => {
                self.navigate(|navigation| navigation.open_home_section(section));
            }
            Event::OpenAddress { path } => {
                self.navigate(|navigation| navigation.open(&path));
                self.check_invite();
                self.open_offer(&path).await;
            }
            Event::OpenInviteLink { link } => {
                if !self.open_offer(&link).await {
                    self.error = Some(Notice::NotAnInviteLink);
                }
            }
            Event::AcceptInvite => self.accept_offer(),
            Event::DismissInvite => self.drop_offer().await,
            Event::SelectSpace { household } => self.select_space(household).await,
            Event::CreateHousehold { name } => self.create_household(&name),
            Event::LeaveHousehold => self.ask(Confirm::Leave),
            Event::RemoveMember { user } => self.ask(Confirm::Remove(user)),
            Event::ConfirmHousehold => self.confirm(),
            Event::DismissConfirm => self.households.confirm = None,
            Event::CreateHouseholdInvite { valid_days } => {
                self.create_household_invite(valid_days);
            }
            Event::CancelHouseholdInvite { id } => self.cancel_household_invite(id),
            Event::DismissHouseholdInviteLink => self.households.invites.new_link = None,
            Event::SetRegistration { registration } => self.set_registration(registration),
            Event::CreateInvite { valid_days } => self.create_invite(valid_days),
            Event::CancelInvite { id } => self.cancel_invite(id),
            Event::DismissInviteLink => self.admin.invites.new_link = None,
            Event::AddTask {
                title,
                note,
                due,
                assignee,
            } => {
                let entered = TaskEntered {
                    title,
                    note,
                    due,
                    assignee,
                    repeat: None,
                };
                self.add_task(entered).await;
            }
            Event::AddRoutine {
                title,
                note,
                kind,
                every_days,
            } => {
                let entered = TaskEntered {
                    title,
                    note,
                    due: None,
                    assignee: None,
                    repeat: Some(NewRepeat { kind, every_days }),
                };
                self.add_task(entered).await;
            }
            Event::CheckRoutine { id } => self.check_routine(&id, true).await,
            Event::UncheckRoutine { id } => self.check_routine(&id, false).await,
            Event::UpdateRoutine {
                id,
                title,
                note,
                kind,
                every_days,
            } => {
                self.update_routine(&id, &title, note, NewRepeat { kind, every_days })
                    .await;
            }
            Event::DeleteTask { id } => self.delete_task(&id).await,
            Event::SetRoutineFilter { kind } => self.tasks.filter = kind,
            Event::SetTaskDone { id, done } => self.set_task_done(&id, done).await,
            Event::AddContact {
                name,
                role,
                phone,
                email,
                note,
            } => {
                let fields = ContactFields {
                    name,
                    role,
                    phone,
                    email,
                    note,
                };
                self.add_contact(fields).await;
            }
            Event::EditContact {
                id,
                name,
                role,
                phone,
                email,
                note,
            } => {
                let fields = ContactFields {
                    name,
                    role,
                    phone,
                    email,
                    note,
                };
                self.edit_contact(&id, fields).await;
            }
            Event::DeleteContact { id } => self.delete_contact(&id).await,
            Event::SetContactSearch { query } => self.contact_query = query,
            Event::AddItem {
                name,
                place,
                quantity,
                note,
            } => {
                let fields = ItemFields {
                    name,
                    place,
                    quantity,
                    note,
                };
                self.add_item(fields).await;
            }
            Event::EditItem {
                id,
                name,
                place,
                quantity,
                note,
            } => {
                let fields = ItemFields {
                    name,
                    place,
                    quantity,
                    note,
                };
                self.edit_item(&id, fields).await;
            }
            Event::DeleteItem { id } => self.delete_item(&id).await,
            Event::SetInventorySearch { query } => self.item_query = query,
            Event::AddNote { title, text } => self.add_note(title, text).await,
            Event::EditNote { id, title, text } => self.edit_note(&id, title, text).await,
            Event::DeleteNote { id } => self.delete_note(&id).await,
            Event::SetNoteSearch { query } => self.notes.search = query,
            Event::AddEntry {
                household,
                title,
                color,
                day,
            } => {
                self.add_entry(household, EntryEntered { title, color, day })
                    .await;
            }
            Event::EditEntry {
                id,
                title,
                color,
                day,
            } => {
                self.edit_entry(&id, EntryEntered { title, color, day })
                    .await
            }
            Event::DeleteEntry { id } => self.delete_entry(&id).await,
            Event::CalendarMonth { delta } => self.move_calendar_month(delta),
            Event::CalendarToday => self.calendar_today(),
            Event::SelectDay { day } => self.select_day(&day),
            Event::SetAppearance { appearance } => self.set_appearance(appearance).await,
            Event::SetDeviceLanguages { languages } => self.device.languages = languages,
            Event::SetDeviceRegion {
                locale,
                utc_offset_minutes,
            } => {
                self.device.locale = Some(locale);
                self.device.utc_offset_minutes = utc_offset_minutes;
            }
            Event::SetRegion { setting, value } => self.set_region(setting, value).await,
            Event::OnboardingNext => self.onboarding_next(),
            Event::OnboardingBack => {
                if !self.profile.saving && !self.profile.uploading {
                    self.error = None;
                    self.profile.back();
                }
            }
            Event::OnboardingSkip => {
                let optional = self
                    .profile
                    .onboarding_view()
                    .is_some_and(|view| view.can_skip);
                if optional && !self.profile.saving && !self.profile.uploading {
                    self.error = None;
                    self.profile.advance();
                }
            }
            Event::SaveProfile {
                handle,
                first_name,
                middle_name,
                surname,
                birthday,
            } => self.save_profile(Entered {
                handle,
                first_name,
                middle_name,
                surname,
                birthday,
            }),
            Event::UploadPicture { data } => self.upload_picture(data),
            Event::RemovePicture => self.remove_picture(),
        }
    }

    /// Changes the screen. Arriving at the admin page fetches its settings
    /// anew, because they may have been changed elsewhere.
    fn navigate(&mut self, change: impl FnOnce(&mut Navigation)) {
        let was_admin = self.navigation.wants_admin();
        let before = self.navigation.destination();
        change(&mut self.navigation);
        if before != self.navigation.destination() {
            // What was wrong with a form is forgotten on leaving it.
            self.profile.problems = Problems::default();
            self.households.bad_name = false;
            self.households.confirm = None;
            self.households.notice = None;
            self.info = None;
        }
        if !self.navigation.wants_admin() {
            self.admin.invites.new_link = None;
        }
        if self.navigation.destination() != Destination::Household {
            self.households.invites.new_link = None;
        } else if before != Destination::Household {
            // Members may have changed since the last visit.
            self.refresh_households();
            self.ensure_data();
        }
        if !was_admin && self.navigation.wants_admin() {
            self.admin.forget_settings();
            self.ensure_data();
        }
    }

    fn set_registration(&mut self, registration: RegistrationMode) {
        let unchanged = self
            .admin
            .settings
            .as_ref()
            .is_none_or(|settings| settings.registration == registration);
        if self.admin.is_admin != Some(true) || self.admin.saving || unchanged {
            return;
        }
        self.error = None;
        self.admin.saving = true;
        let session = self.session;
        let body = serde_json::to_string(&ServerSettings { registration });
        let request = self.put(rest::SETTINGS_PATH, body);
        self.call(request, move |result| Msg::SettingsSaved {
            session,
            result,
        });
    }

    async fn settings_loaded(&mut self, result: Result<ServerSettings, Failure>) {
        self.admin.loading = false;
        match result {
            Ok(settings) => self.admin.settings = Some(settings),
            // The next tick or visit tries again.
            Err(failure) => self.rest_failed(Notice::LoadSettings, failure).await,
        }
    }

    async fn settings_saved(&mut self, result: Result<ServerSettings, Failure>) {
        self.admin.saving = false;
        match result {
            Ok(settings) => self.admin.settings = Some(settings),
            Err(failure) => {
                // The change may have arrived even though the reply did not,
                // so ask what the setting is now.
                self.admin.settings = None;
                self.rest_failed(Notice::SaveSettings, failure).await;
                self.ensure_data();
            }
        }
    }

    // ---- invites ------------------------------------------------------------

    /// Asks whether the open invite link works. Nobody signed in needs to
    /// know: the link is for a new account.
    fn check_invite(&mut self) {
        if self.token.is_some() {
            return;
        }
        let Some(joining) = &mut self.navigation.joining else {
            return;
        };
        joining.state = LinkState::Checking;
        let token = joining.token.clone();
        let body = serde_json::to_string(&CheckInviteRequest {
            token: token.clone(),
        });
        let request = self.post(rest::INVITE_CHECK_PATH, body, false);
        self.call(request, move |result| Msg::InviteChecked { token, result });
    }

    fn invite_checked(&mut self, token: &str, result: Result<(), Failure>) {
        let Some(joining) = &mut self.navigation.joining else {
            return;
        };
        if joining.token != token || joining.state != LinkState::Checking {
            return;
        }
        joining.state = LinkState::Open;
        if let Err(Failure::Other(reason)) = result {
            match invite::refusal(reason) {
                Some(code) => joining.state = LinkState::Refused(code),
                // Registering will tell whether the link works.
                None => self.error = Some(Notice::CheckInvite(reason)),
            }
        }
    }

    fn create_invite(&mut self, valid_days: u32) {
        if self.admin.is_admin != Some(true) || self.admin.invites.creating {
            return;
        }
        self.error = None;
        self.admin.invites.new_link = None;
        self.admin.invites.creating = true;
        self.admin.invites.changing();
        let session = self.session;
        let body = serde_json::to_string(&CreateInviteRequest {
            valid_days: Some(valid_days),
        });
        let request = self.post(rest::INVITES_PATH, body, true);
        self.call(request, move |result| Msg::InviteCreated {
            session,
            result,
        });
    }

    async fn invite_created(&mut self, result: Result<CreatedInvite, Failure>) {
        self.admin.invites.creating = false;
        match result {
            Ok(created) => {
                // A link for a page that was left is not kept around.
                if self.navigation.wants_admin() {
                    let link = format!("{INVITE_ADDRESS}#{}", created.token);
                    self.admin.invites.new_link = Some(link);
                }
                if let Some(list) = &mut self.admin.invites.list {
                    list.insert(0, created.invite);
                }
            }
            // It may exist all the same; the list will show it.
            Err(failure) => self.rest_failed(Notice::CreateInvite, failure).await,
        }
        self.ensure_data();
    }

    fn cancel_invite(&mut self, id: u64) {
        if self.admin.is_admin != Some(true) || self.admin.invites.cancelling.is_some() {
            return;
        }
        self.error = None;
        self.admin.invites.cancelling = Some(id);
        self.admin.invites.changing();
        let session = self.session;
        let request = self.delete(&rest::invite_path(id));
        self.call(request, move |result| Msg::InviteCancelled {
            session,
            id,
            result,
        });
    }

    async fn invite_cancelled(&mut self, id: u64, result: Result<(), Failure>) {
        self.admin.invites.cancelling = None;
        match result {
            Ok(()) => {
                if let Some(list) = &mut self.admin.invites.list {
                    list.retain(|invite| invite.id != id);
                }
                // The link on show may be the one that no longer works.
                self.admin.invites.new_link = None;
            }
            Err(failure) => self.rest_failed(Notice::CancelInvite, failure).await,
        }
        self.ensure_data();
    }

    async fn invites_loaded(&mut self, writes: u64, result: Result<InvitesResponse, Failure>) {
        self.admin.invites.loading = false;
        match result {
            Ok(response) if writes == self.admin.invites.writes => {
                self.admin.invites.list = Some(response.invites);
                self.admin.invites.fresh = true;
            }
            // A change sent meanwhile makes this answer too old to use.
            Ok(_) => self.ensure_data(),
            // The next tick or visit tries again.
            Err(failure) => self.rest_failed(Notice::LoadInvites, failure).await,
        }
    }

    async fn init(&mut self) {
        if self.token.is_some() || self.status != ConnectionState::LoggedOut {
            return;
        }
        if let Ok(Some(saved)) = self.deps.storage.get(APPEARANCE_KEY).await {
            // An unknown value, perhaps from a newer build, follows the device.
            self.appearance = Appearance::from_saved(&saved).unwrap_or_default();
        }
        if let Ok(Some(saved)) = self.deps.storage.get(LANGUAGE_KEY).await {
            // An unknown language, perhaps from a newer build, follows the device.
            self.profile.cached_language = Language::from_code(&saved);
        }
        let complete = self.deps.storage.get(COMPLETE_KEY).await;
        self.profile.known_complete = matches!(complete, Ok(Some(_)));
        if let Ok(Some(name)) = self.deps.storage.get(EMAIL_KEY).await {
            self.last_email = name;
        }
        if let Ok(Some(id)) = self.deps.storage.get(CHANNEL_KEY).await {
            self.preferred_channel = id.parse().ok().map(ChannelId);
        }
        self.restore_households().await;
        self.load_tasks().await;
        self.load_contacts().await;
        self.load_items().await;
        self.load_notes().await;
        self.load_calendar().await;
        match self.deps.keychain.get(TOKEN_KEY).await {
            Ok(Some(token)) => self.start_session(token),
            Ok(None) => {}
            Err(e) => {
                tracing::warn!(error = %e, "could not read the saved session");
                self.error = Some(Notice::SavedSession);
            }
        }
    }

    // ---- profile ------------------------------------------------------------

    /// Keeps what the next start needs before the server has answered.
    async fn remember_profile(&mut self) {
        let language = self
            .profile
            .chosen(RegionSetting::Language)
            .and_then(|code| Language::from_code(&code));
        let language = language.map_or(DEVICE_LANGUAGE, Language::code);
        if let Err(e) = self.deps.storage.set(LANGUAGE_KEY, language).await {
            tracing::warn!(error = %e, "could not save the language");
        }
        if self
            .profile
            .saved
            .as_ref()
            .is_some_and(Profile::is_complete)
        {
            self.profile.known_complete = true;
            if let Err(e) = self.deps.storage.set(COMPLETE_KEY, "yes").await {
                tracing::warn!(error = %e, "could not save the profile state");
            }
        }
    }

    /// Takes the server's profile and fetches its picture if that is new.
    async fn accept_profile(&mut self, profile: Profile) {
        self.profile.accept(profile);
        // Others, and so this account too, go by the handle.
        let saved = self.profile.saved.as_ref();
        if let (Some(me), Some(handle)) = (&mut self.chat.me, saved.and_then(|p| p.handle.as_ref()))
        {
            me.name.clone_from(handle);
        }
        self.remember_profile().await;
        let version = self.profile.saved.as_ref().and_then(|p| p.picture);
        if version.is_none() {
            self.hold_picture(None, None);
        }
        self.ensure_data();
    }

    fn hold_picture(&mut self, version: Option<u64>, file: Option<Vec<u8>>) {
        let held = file.is_some();
        let mut slot = self
            .picture_slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if !held && slot.is_none() {
            self.profile.picture_version = version;
            return;
        }
        *slot = file.map(Arc::from);
        self.profile.picture_version = version;
        self.picture_changes += 1;
        self.picture_revision = if held { self.picture_changes } else { 0 };
    }

    async fn profile_loaded(&mut self, writes: u64, result: Result<Profile, Failure>) {
        self.profile.loading = false;
        match result {
            // A change sent meanwhile makes this answer too old to use. The
            // next tick reads again.
            Ok(profile) if writes == self.profile.writes => {
                self.profile.stale = false;
                self.accept_profile(profile).await;
            }
            Ok(_) => {}
            Err(failure) => self.rest_failed(Notice::LoadProfile, failure).await,
        }
    }

    fn onboarding_next(&mut self) {
        use OnboardingStep as Step;
        if self.profile.saving || self.profile.uploading {
            return;
        }
        match self.profile.onboarding {
            Some(Step::Welcome | Step::Region | Step::Picture) => self.profile.advance(),
            Some(Step::Done) => {
                self.profile.advance();
                self.navigate(|navigation| navigation.go(Destination::Today));
            }
            _ => return,
        }
        self.error = None;
    }

    fn save_profile(&mut self, entered: Entered) {
        use OnboardingStep as Step;
        if self.token.is_none() || self.profile.saving {
            return;
        }
        let Some(saved) = &self.profile.saved else {
            return;
        };
        self.error = None;
        self.info = None;
        let step = self.profile.onboarding;
        // A required step cannot be passed by leaving its field out.
        let missing = match step {
            Some(Step::Handle) => entered.handle.is_none() && saved.handle.is_none(),
            Some(Step::Name) => entered.first_name.is_none() && saved.first_name.is_none(),
            _ => false,
        };
        if missing {
            return;
        }
        let now = self.deps.clock.now_ms();
        let change = match profile::check(entered, saved, &self.device, now) {
            Ok(change) => change,
            Err(problems) => {
                self.profile.problems = problems;
                return;
            }
        };
        self.profile.problems = Problems::default();
        if change == ProfileUpdate::default() {
            self.details_saved(step);
            return;
        }
        self.profile.saving = true;
        self.profile.writes += 1;
        let session = self.session;
        let body = serde_json::to_string(&change);
        let request = self.post(wire::PROFILE_PATH, body, true);
        self.call(request, move |result| Msg::ProfileSaved {
            session,
            step,
            sent: change,
            result,
        });
    }

    /// Moves the wizard on, or says that the profile page was saved.
    fn details_saved(&mut self, step: Option<OnboardingStep>) {
        match step {
            Some(step) if self.profile.onboarding == Some(step) => self.profile.advance(),
            Some(_) => {}
            None => self.info = Some(Notice::ProfileSaved),
        }
    }

    async fn profile_saved(
        &mut self,
        step: Option<OnboardingStep>,
        sent: ProfileUpdate,
        result: Result<Profile, Failure>,
    ) {
        self.profile.saving = false;
        match result {
            Ok(profile) => {
                self.accept_profile(profile).await;
                self.details_saved(step);
            }
            Err(Failure::Other(Reason::Code(code))) if Problem::from_code(code).is_some() => {
                if let Some(problem) = Problem::from_code(code) {
                    self.profile.problems.place(problem, &sent);
                }
            }
            Err(failure) => {
                // The change may have arrived even though the reply did not.
                self.profile.stale = true;
                self.rest_failed(Notice::SaveProfile, failure).await;
            }
        }
    }

    async fn set_region(&mut self, setting: RegionSetting, value: Option<String>) {
        if self.token.is_none() || self.profile.saved.is_none() {
            return;
        }
        let value = value.unwrap_or_default();
        if self.profile.chosen(setting).unwrap_or_default() == value {
            return;
        }
        self.error = None;
        self.info = None;
        self.profile.pending.push_back((setting, value));
        if self.profile.pending.len() == 1 {
            self.send_region();
        }
        self.remember_profile().await;
    }

    /// Sends the oldest unconfirmed region setting. One at a time, so that the
    /// last choice is also the last to arrive.
    fn send_region(&mut self) {
        let Some((setting, value)) = self.profile.pending.front().cloned() else {
            return;
        };
        let mut change = ProfileUpdate::default();
        *match setting {
            RegionSetting::Language => &mut change.language,
            RegionSetting::Format => &mut change.format_locale,
            RegionSetting::Currency => &mut change.currency,
            RegionSetting::FirstWeekday => &mut change.first_weekday,
        } = Some(value);
        self.profile.writes += 1;
        let session = self.session;
        let body = serde_json::to_string(&change);
        let request = self.post(wire::PROFILE_PATH, body, true);
        self.call(request, move |result| Msg::RegionSaved { session, result });
    }

    async fn region_saved(&mut self, result: Result<Profile, Failure>) {
        // A choice that was refused is dropped, and so shown as before.
        self.profile.pending.pop_front();
        match result {
            Ok(profile) => self.accept_profile(profile).await,
            Err(failure) => {
                self.profile.stale = true;
                self.remember_profile().await;
                self.rest_failed(Notice::SaveProfile, failure).await;
            }
        }
        self.send_region();
    }

    fn upload_picture(&mut self, data: String) {
        if self.token.is_none() || self.profile.saved.is_none() || self.profile.uploading {
            return;
        }
        self.error = None;
        self.info = None;
        let (file, problem) = match BASE64.decode(&data) {
            Ok(file) => {
                let problem = profile::picture_problem(&file);
                (file, problem)
            }
            Err(_) => (Vec::new(), Some(Problem::NotAnImage)),
        };
        self.profile.problems.picture = problem;
        if problem.is_some() {
            return;
        }
        self.profile.uploading = true;
        self.profile.writes += 1;
        let session = self.session;
        let body = serde_json::to_string(&Picture { data });
        let request = self.put(wire::PICTURE_PATH, body);
        self.call(request, move |result| Msg::PictureSaved {
            session,
            file: Some(file),
            result,
        });
    }

    fn remove_picture(&mut self) {
        let has = self
            .profile
            .saved
            .as_ref()
            .is_some_and(|p| p.picture.is_some());
        if self.token.is_none() || !has || self.profile.uploading {
            return;
        }
        self.error = None;
        self.info = None;
        self.profile.problems.picture = None;
        self.profile.uploading = true;
        self.profile.writes += 1;
        let session = self.session;
        let request = self.delete(wire::PICTURE_PATH);
        self.call(request, move |result| Msg::PictureSaved {
            session,
            file: None,
            result,
        });
    }

    async fn picture_saved(&mut self, file: Option<Vec<u8>>, result: Result<Profile, Failure>) {
        self.profile.uploading = false;
        match result {
            Ok(profile) => {
                // The file is at hand, so it is not fetched back.
                self.hold_picture(profile.picture, file);
                self.accept_profile(profile).await;
            }
            // A proxy in front of the server may refuse a large file itself.
            Err(Failure::Other(Reason::Status(413))) => {
                self.profile.problems.picture = Some(Problem::PictureTooLarge);
            }
            Err(Failure::Other(Reason::Code(code))) if Problem::from_code(code).is_some() => {
                self.profile.problems.picture = Problem::from_code(code);
            }
            Err(failure) => {
                self.profile.stale = true;
                self.rest_failed(Notice::SaveProfile, failure).await;
            }
        }
    }

    async fn picture_loaded(&mut self, version: u64, result: Result<Picture, Failure>) {
        self.profile.loading_picture = false;
        match result {
            Ok(picture) => {
                let current = self.profile.saved.as_ref().and_then(|p| p.picture);
                if current != Some(version) {
                    return self.ensure_data();
                }
                match BASE64.decode(picture.data) {
                    Ok(file) => self.hold_picture(Some(version), Some(file)),
                    Err(e) => tracing::warn!(error = %e, "could not decode the picture"),
                }
            }
            // The initials show until the next tick tries again.
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(_)) => {}
        }
    }

    async fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
        let saved = appearance.saved();
        if let Err(e) = self.deps.storage.set(APPEARANCE_KEY, saved).await {
            tracing::warn!(error = %e, "could not save the appearance");
        }
    }

    /// Signs in or registers: both send an email and a password and get a
    /// session back.
    fn authenticate(&mut self, path: &str, email: String, password: String) {
        let email = email.trim().to_owned();
        if self.token.is_some()
            || self.status == ConnectionState::SigningIn
            || email.is_empty()
            || password.is_empty()
        {
            return;
        }
        self.session += 1;
        self.status = ConnectionState::SigningIn;
        self.error = None;
        self.info = None;
        self.last_email = email.clone();
        // This may be another account than the one seen complete before.
        self.profile.known_complete = false;

        let session = self.session;
        let body = if path == rest::REGISTER_PATH {
            let joining = self.navigation.joining.as_ref();
            serde_json::to_string(&RegisterRequest {
                email,
                password,
                invite: joining.map(|joining| joining.token.clone()),
            })
        } else {
            serde_json::to_string(&LoginRequest { email, password })
        };
        let request = self.post(path, body, false);
        self.call(request, move |result| Msg::LoggedIn { session, result });
    }

    fn post(
        &self,
        path: &str,
        body: serde_json::Result<String>,
        with_token: bool,
    ) -> Result<HttpRequest, Failure> {
        body.map(|body| HttpRequest {
            method: Method::Post,
            url: self.url(path),
            bearer: if with_token { self.token.clone() } else { None },
            json_body: Some(body),
        })
        .map_err(|e| {
            tracing::error!(error = %e, "could not encode a request");
            Failure::Other(Reason::Unreadable)
        })
    }

    /// Ends the session on the server, as far as it can be reached, and then
    /// here. The token is forgotten here either way.
    async fn log_out(&mut self) {
        if self.token.is_some() {
            let request = self.post(rest::LOGOUT_PATH, Ok(String::new()), true);
            self.call(request, |_: Result<(), Failure>| Msg::SignedOut);
        }
        self.forget_households().await;
        self.forget_tasks().await;
        self.forget_contacts().await;
        self.forget_items().await;
        self.forget_notes().await;
        self.forget_calendar().await;
        self.sign_out(None).await;
    }

    fn change_password(&mut self, current_password: String, new_password: String) {
        if self.token.is_none() || self.changing_password {
            return;
        }
        self.error = None;
        self.info = None;
        self.changing_password = true;
        let session = self.session;
        let body = serde_json::to_string(&ChangePasswordRequest {
            current_password,
            new_password,
        });
        let request = self.post(rest::PASSWORD_PATH, body, true);
        self.call(request, move |result| Msg::PasswordChanged {
            session,
            result,
        });
    }

    async fn password_changed(&mut self, result: Result<(), Failure>) {
        self.changing_password = false;
        match result {
            Ok(()) => self.info = Some(Notice::PasswordChanged),
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(Reason::Code(ErrorCode::InvalidCredentials))) => {
                self.error = Some(Notice::PasswordRefused);
            }
            Err(Failure::Other(reason)) => self.error = Some(Notice::SignInFailed(reason)),
        }
    }

    async fn logged_in(&mut self, result: Result<LoginResponse, Failure>) {
        match result {
            Ok(response) => {
                // A failed write only means signing in again next launch.
                if let Err(e) = self.deps.keychain.set(TOKEN_KEY, &response.token).await {
                    tracing::warn!(error = %e, "could not save the session");
                }
                if let Err(e) = self.deps.storage.set(EMAIL_KEY, &self.last_email).await {
                    tracing::warn!(error = %e, "could not save the email");
                }
                // Whatever link was open has done its part.
                self.navigation.joining = None;
                self.tasks_for(response.user.id);
                self.contacts_for(response.user.id);
                self.items_for(response.user.id);
                self.notes_for(response.user.id);
                self.calendar_for(response.user.id);
                self.chat.me = Some(response.user);
                self.admin.is_admin = Some(response.is_admin);
                self.start_session(response.token);
            }
            Err(failure) => {
                self.status = ConnectionState::LoggedOut;
                if let Failure::Other(reason) = &failure
                    && let Some(code) = invite::refusal(*reason)
                    && let Some(joining) = &mut self.navigation.joining
                {
                    joining.state = LinkState::Refused(code);
                    return;
                }
                self.error = Some(match failure {
                    Failure::Unauthorized
                    | Failure::Other(Reason::Code(ErrorCode::InvalidCredentials)) => {
                        Notice::SignInRefused
                    }
                    Failure::Other(Reason::Code(ErrorCode::VersionMismatch)) => {
                        Notice::UpdateRequired
                    }
                    Failure::Other(reason) => Notice::SignInFailed(reason),
                });
            }
        }
    }

    fn start_session(&mut self, token: String) {
        self.token = Some(token);
        self.attempt = 0;
        if self.background {
            self.status = ConnectionState::Offline;
        } else {
            self.status = ConnectionState::Connecting;
            self.connect(Duration::ZERO);
        }
    }

    async fn sign_out(&mut self, error: Option<Notice>) {
        self.session += 1;
        let admin_unanswered = self.navigation.wants_admin() && self.admin.is_admin.is_none();
        self.navigation.reset(admin_unanswered);
        self.admin = Admin::default();
        // The chosen space stays, for the same person signing in again; for
        // anyone else it is not on the list.
        self.households = Households {
            space: self.households.space,
            form_revision: self.households.form_revision + 1,
            ..Households::default()
        };
        if let Some(offer) = &mut self.offer {
            offer.accepting = false;
        }
        // The next person on this device starts afresh. The revision goes on
        // counting, so that no shell takes their details for the same ones.
        self.profile = ProfileState {
            revision: self.profile.revision,
            ..ProfileState::default()
        };
        self.hold_picture(None, None);
        for key in [LANGUAGE_KEY, COMPLETE_KEY] {
            if let Err(e) = self.deps.storage.remove(key).await {
                tracing::warn!(error = %e, "could not forget the profile");
            }
        }
        self.drop_connection();
        self.token = None;
        // What is kept on the device stays, for the same person signing in
        // again; replies to requests still on their way are dropped.
        self.tasks.sending = false;
        self.tasks.fetching = false;
        self.tasks.unreachable = false;
        self.contacts.sending = false;
        self.contacts.fetching = false;
        self.contacts.unreachable = false;
        self.inventory.sending = false;
        self.inventory.fetching = false;
        self.inventory.unreachable = false;
        self.notes.sending = false;
        self.notes.fetching = false;
        self.notes.unreachable = false;
        self.calendar.sending = false;
        self.calendar.fetching = false;
        self.calendar.unreachable = false;
        // Keep counting epochs so no old history reply can ever match.
        let epoch = self.chat.epoch + 1;
        self.chat = Chat {
            epoch,
            ..Chat::default()
        };
        self.loading_channels = false;
        self.info = None;
        self.changing_password = false;
        self.draft_revision += 1;
        self.status = ConnectionState::LoggedOut;
        self.error = error;
        if let Err(e) = self.deps.keychain.remove(TOKEN_KEY).await {
            tracing::warn!(error = %e, "could not forget the session");
        }
        self.check_invite();
    }

    async fn select(&mut self, channel: ChannelId) {
        if self.token.is_none() || self.chat.selected == Some(channel) {
            return;
        }
        self.chat.selected = Some(channel);
        self.preferred_channel = Some(channel);
        let log = self.chat.log(channel);
        log.unread = 0;
        log.skip_newest = 0;
        self.draft_revision += 1;
        self.ensure_data();
        let id = channel.to_string();
        if let Err(e) = self.deps.storage.set(CHANNEL_KEY, &id).await {
            tracing::warn!(error = %e, "could not save the selected channel");
        }
    }

    fn send_message(&mut self, channel: ChannelId, text: &str) {
        let text = text.trim();
        if self.token.is_none() || text.is_empty() {
            return;
        }
        if text.chars().count() > MAX_MESSAGE_CHARS {
            self.error = Some(Notice::MessageLimit(MAX_MESSAGE_CHARS));
            return;
        }
        let nonce = Uuid::new_v4();
        self.chat.outbox.push(Pending {
            nonce,
            channel,
            text: text.to_owned(),
            created_ms: self.deps.clock.now_ms(),
            delivery: Delivery::Queued,
        });
        let log = self.chat.log(channel);
        log.draft.clear();
        log.skip_newest = 0;
        self.draft_revision += 1;
        self.show_sending_later();
        self.transmit(nonce);
    }

    fn retry(&mut self, nonce: Uuid) {
        let failed = self
            .chat
            .outbox
            .iter_mut()
            .find(|p| p.nonce == nonce && p.delivery == Delivery::Failed);
        if let Some(pending) = failed {
            pending.delivery = Delivery::Queued;
            self.show_sending_later();
            self.transmit(nonce);
        }
    }

    /// Builds the view again once a queued message has waited long enough to
    /// show as sending.
    fn show_sending_later(&self) {
        let clock = self.deps.clock.clone();
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            clock.sleep(Duration::from_millis(SENDING_DELAY_MS)).await;
            let _ = tx.unbounded_send(Msg::Refresh);
        }));
    }

    /// Sends a queued message if the connection is usable. Otherwise the next
    /// successful connection sends it.
    fn transmit(&mut self, nonce: Uuid) {
        if !self.ready {
            return;
        }
        let Some(pending) = self.chat.outbox.iter().find(|p| p.nonce == nonce) else {
            return;
        };
        let channel = pending.channel;
        let body = serde_json::to_string(&SendRequest {
            text: pending.text.clone(),
            nonce,
        });
        let path = format!("{}/{channel}/messages", rest::CHANNELS_PATH);
        let session = self.session;
        let request = self.post(&path, body, true);
        self.call(request, move |result| Msg::MessageSent {
            session,
            nonce,
            result,
        });
    }

    async fn message_sent(&mut self, nonce: Uuid, result: Result<Sequenced, Failure>) {
        match result {
            Ok(Sequenced { seq, msg }) => {
                self.chat.message_created(seq, msg);
                self.chat.ack(nonce);
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(Reason::Unreachable)) => {
                // Sent again once the server can be reached.
                self.connection_lost();
            }
            Err(Failure::Other(reason)) => {
                let code = match reason {
                    Reason::Code(code) => code,
                    _ => ErrorCode::Internal,
                };
                self.chat.reject(nonce, code);
                self.error = Some(Notice::Server(code));
            }
        }
    }

    fn load_older(&mut self) {
        let Some(channel) = self.chat.selected else {
            return;
        };
        let page = self.config.page_size;
        let log = self.chat.log(channel);
        let limit = if log.limit == 0 { page } else { log.limit };
        if limit < MAX_WINDOW {
            log.limit = limit.saturating_add(page).min(MAX_WINDOW);
        } else {
            // The window is full: slide it back instead of growing it.
            let oldest_useful = log.messages.len() as u32;
            log.skip_newest = log.skip_newest.saturating_add(page).min(oldest_useful);
        }
        self.fill_window(channel);
    }

    // ---- REST -------------------------------------------------------------

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.config.server_url.trim_end_matches('/'))
    }

    /// Runs a request in the background and reports the decoded reply.
    fn call<T, F>(&self, request: Result<HttpRequest, Failure>, reply: F)
    where
        T: DeserializeOwned + 'static,
        F: FnOnce(Result<T, Failure>) -> Msg + platform::MaybeSend + 'static,
    {
        let http = self.deps.http.clone();
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            let result = match request {
                Ok(request) => fetch(http, request).await,
                Err(failure) => Err(failure),
            };
            let _ = tx.unbounded_send(reply(result));
        }));
    }

    fn put(&self, path: &str, body: serde_json::Result<String>) -> Result<HttpRequest, Failure> {
        self.post(path, body, true).map(|request| HttpRequest {
            method: Method::Put,
            ..request
        })
    }

    fn get(&self, path: &str) -> Result<HttpRequest, Failure> {
        Ok(HttpRequest {
            method: Method::Get,
            url: self.url(path),
            bearer: self.token.clone(),
            json_body: None,
        })
    }

    fn delete(&self, path: &str) -> Result<HttpRequest, Failure> {
        self.get(path).map(|request| HttpRequest {
            method: Method::Delete,
            ..request
        })
    }

    /// Fetches whatever the screen needs and does not have yet.
    fn ensure_data(&mut self) {
        if !self.ready {
            return;
        }
        if self.profile.stale
            && !self.profile.loading
            && !self.profile.saving
            && !self.profile.uploading
            && self.profile.pending.is_empty()
        {
            self.profile.loading = true;
            let session = self.session;
            let writes = self.profile.writes;
            let request = self.get(wire::PROFILE_PATH);
            self.call(request, move |result| Msg::ProfileLoaded {
                session,
                writes,
                result,
            });
        }
        let picture = self.profile.saved.as_ref().and_then(|p| p.picture);
        if let Some(version) = picture
            && self.profile.picture_version != Some(version)
            && !self.profile.loading_picture
            && !self.profile.uploading
        {
            self.profile.loading_picture = true;
            let session = self.session;
            let request = self.get(wire::PICTURE_PATH);
            self.call(request, move |result| Msg::PictureLoaded {
                session,
                version,
                result,
            });
        }
        self.ensure_households();
        if self.chat.channels.is_empty() && !self.loading_channels {
            self.loading_channels = true;
            let session = self.session;
            let request = self.get(rest::CHANNELS_PATH);
            self.call(request, move |result| Msg::Channels { session, result });
        }
        if let Some(channel) = self.chat.selected
            && self.chat.log(channel).history == History::NotLoaded
        {
            self.chat.log(channel).history = History::Loading;
            self.fetch_history(channel, None);
        }
        if self.navigation.wants_admin() && self.admin.wants_settings() {
            self.admin.loading = true;
            let session = self.session;
            let request = self.get(rest::SETTINGS_PATH);
            self.call(request, move |result| Msg::SettingsLoaded {
                session,
                result,
            });
        }
        if self.navigation.wants_admin()
            && self.admin.is_admin == Some(true)
            && self.admin.invites.wants_list()
        {
            self.admin.invites.loading = true;
            let session = self.session;
            let writes = self.admin.invites.writes;
            let request = self.get(rest::INVITES_PATH);
            self.call(request, move |result| Msg::InvitesLoaded {
                session,
                writes,
                result,
            });
        }
    }

    /// Fetches an older page if the window reaches past the cache.
    fn fill_window(&mut self, channel: ChannelId) {
        let page = self.config.page_size;
        let ready = self.ready;
        let log = self.chat.log(channel);
        let limit = if log.limit == 0 { page } else { log.limit };
        let wanted = log.skip_newest.saturating_add(limit) as usize;
        if !ready
            || log.history != History::Loaded
            || !log.has_older
            || log.loading_older
            || log.messages.len() >= wanted
        {
            return;
        }
        let before = log.messages.keys().next().copied();
        log.loading_older = true;
        self.fetch_history(channel, before);
    }

    fn fetch_history(&self, channel: ChannelId, before: Option<u64>) {
        self.request_history(channel, before, false);
    }

    fn request_history(&self, channel: ChannelId, before: Option<u64>, poll: bool) {
        let session = self.session;
        let epoch = self.chat.epoch;
        let older = before.is_some();
        let path = rest::history_path(channel, before, self.config.page_size);
        self.call(self.get(&path), move |result| Msg::History {
            session,
            epoch,
            channel,
            older,
            poll,
            result,
        });
    }

    async fn channels_loaded(&mut self, result: Result<ChannelsResponse, Failure>) {
        self.loading_channels = false;
        match result {
            Ok(response) => {
                self.chat.channels = response.channels;
                let exists = |id: &ChannelId| self.chat.channels.iter().any(|c| c.id == *id);
                if !self.chat.selected.as_ref().is_some_and(exists) {
                    let selected = self
                        .preferred_channel
                        .filter(exists)
                        .or_else(|| self.chat.channels.first().map(|c| c.id));
                    self.chat.selected = selected;
                    self.draft_revision += 1;
                }
                self.ensure_data();
            }
            Err(failure) => self.rest_failed(Notice::LoadChannels, failure).await,
        }
    }

    async fn history_loaded(
        &mut self,
        channel: ChannelId,
        older: bool,
        poll: bool,
        result: Result<HistoryResponse, Failure>,
    ) {
        if poll {
            // Only what is new; the rest of the log stays as it is.
            if let Ok(page) = result {
                for item in page.messages {
                    self.chat.message_created(item.seq, item.msg);
                }
            }
            return;
        }
        match result {
            Ok(page) => {
                self.chat.history(channel, page.messages, page.has_more);
                // A large window may need more than one page.
                self.fill_window(channel);
            }
            Err(failure) => {
                // The next tick or channel switch tries again.
                let log = self.chat.log(channel);
                if older {
                    log.loading_older = false;
                } else {
                    log.history = History::NotLoaded;
                }
                self.rest_failed(Notice::LoadMessages, failure).await;
            }
        }
    }

    async fn rest_failed(&mut self, notice: fn(Reason) -> Notice, failure: Failure) {
        match failure {
            Failure::Unauthorized => self.session_expired().await,
            Failure::Other(reason) => self.error = Some(notice(reason)),
        }
    }

    async fn session_expired(&mut self) {
        self.sign_out(Some(Notice::SessionExpired)).await;
    }

    // ---- connection -------------------------------------------------------

    fn may_connect(&self) -> bool {
        self.token.is_some() && self.status != ConnectionState::UpdateRequired
    }

    /// Abandons the current attempt.
    fn drop_connection(&mut self) {
        self.generation += 1;
        self.ready = false;
    }

    /// Asks the server about the session after `delay`. An answer means the
    /// server is there and accepts the token.
    fn connect(&mut self, delay: Duration) {
        self.drop_connection();
        self.check_session(delay);
    }

    fn check_session(&self, delay: Duration) {
        let generation = self.generation;
        let path = format!(
            "{}?version={}",
            rest::SESSION_PATH,
            self.config.protocol_version
        );
        let request = self.get(&path);
        let http = self.deps.http.clone();
        let clock = self.deps.clock.clone();
        let tx = self.tx.clone();
        self.deps.spawner.spawn(Box::pin(async move {
            if !delay.is_zero() {
                clock.sleep(delay).await;
            }
            let result = match request {
                Ok(request) => fetch(http, request).await,
                Err(failure) => Err(failure),
            };
            let _ = tx.unbounded_send(Msg::Connected { generation, result });
        }));
    }

    async fn connected(&mut self, result: Result<SessionResponse, Failure>) {
        let SessionResponse { user, is_admin } = match result {
            Ok(session) => session,
            Err(Failure::Unauthorized) => return self.session_expired().await,
            Err(Failure::Other(Reason::Code(ErrorCode::VersionMismatch))) => {
                self.drop_connection();
                self.status = ConnectionState::UpdateRequired;
                self.error = Some(Notice::UpdateRequired);
                return;
            }
            Err(Failure::Other(reason)) => {
                tracing::debug!(?reason, "the server did not accept the session");
                return self.connection_lost();
            }
        };
        if self.ready {
            // Still there. What others changed comes with the next fetches.
            return;
        }
        self.admin.is_admin = Some(is_admin);
        self.ready = true;
        self.attempt = 0;
        self.status = ConnectionState::Online;
        self.error = None;
        self.tasks_for(user.id);
        self.tasks.fetch_due = true;
        self.contacts_for(user.id);
        self.contacts.fetch_due = true;
        self.items_for(user.id);
        self.inventory.fetch_due = true;
        self.notes_for(user.id);
        self.notes.fetch_due = true;
        self.calendar_for(user.id);
        self.calendar.fetch_due = true;
        self.chat.ready(user);
        // It may have changed on another device.
        self.profile.stale = true;
        self.refresh_households();
        let queued: Vec<Uuid> = self
            .chat
            .outbox
            .iter()
            .filter(|p| p.delivery == Delivery::Queued)
            .map(|p| p.nonce)
            .collect();
        for nonce in queued {
            self.transmit(nonce);
        }
        self.ensure_data();
        self.sync_tasks();
        self.sync_contacts();
        self.sync_items();
        self.sync_notes();
        self.sync_calendar();
    }

    fn connection_lost(&mut self) {
        if !self.may_connect() || self.background {
            return;
        }
        self.attempt = self.attempt.saturating_add(1);
        self.status = ConnectionState::Reconnecting {
            attempt: self.attempt,
        };
        let random = Uuid::new_v4().as_u64_pair().0;
        let delay = backoff::delay(
            self.attempt,
            self.config.backoff_base,
            self.config.backoff_max,
            random,
        );
        self.connect(delay);
    }

    fn start_ticker(&self) {
        let clock = self.deps.clock.clone();
        let tx = self.tx.clone();
        let interval = self.config.poll_interval;
        self.deps.spawner.spawn(Box::pin(async move {
            loop {
                clock.sleep(interval).await;
                if tx.unbounded_send(Msg::Tick).is_err() {
                    return;
                }
            }
        }));
    }

    /// Nothing is pushed to the app, so each tick asks the server whether the
    /// session still works and what changed.
    fn tick(&mut self) {
        self.sync_tasks();
        self.sync_contacts();
        self.sync_items();
        self.sync_notes();
        self.sync_calendar();
        if !self.may_connect() || self.background {
            return;
        }
        if self.ready {
            self.check_session(Duration::ZERO);
            // Someone else may have changed them, or removed this person.
            self.refresh_households();
            self.tasks.fetch_due = true;
            self.contacts.fetch_due = true;
            self.inventory.fetch_due = true;
            self.notes.fetch_due = true;
            self.calendar.fetch_due = true;
            self.refresh_chat();
            self.ensure_data();
        }
    }

    /// Fetches the newest messages of the selected channel again, which is the
    /// only way to learn of messages others sent.
    fn refresh_chat(&mut self) {
        if let Some(channel) = self.chat.selected
            && self.chat.log(channel).history == History::Loaded
        {
            self.request_history(channel, None, true);
        }
    }
}

/// The settings categories in the order the menu lists them. The server's own
/// settings are for the admin only.
fn settings_menu(is_admin: bool) -> Vec<Destination> {
    [
        Some(Destination::Profile),
        Some(Destination::Appearance),
        Some(Destination::Household),
        is_admin.then_some(Destination::Admin),
        Some(Destination::About),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What the Home overview lists, with a count where one helps.
fn home_overview(vm: &ViewModel) -> Vec<HomeEntry> {
    let count = |n: Option<usize>| n.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    HomeSection::ALL
        .into_iter()
        .map(|section| HomeEntry {
            section,
            count: match section {
                HomeSection::Tasks => count(
                    vm.tasks
                        .as_ref()
                        .map(|t| t.home.iter().filter(|task| !task.done).count()),
                ),
                HomeSection::Contacts => vm.contacts.as_ref().map(|c| c.total),
                HomeSection::Inventory => vm.inventory.as_ref().map(|i| i.total),
                HomeSection::Notes => count(
                    vm.notes
                        .as_ref()
                        .map(|n| n.rows.len())
                        .filter(|_| vm.notes.as_ref().is_some_and(|n| !n.searching)),
                ),
                HomeSection::Routines => count(vm.tasks.as_ref().map(|t| t.routines.len())),
                HomeSection::Calendar => None,
            },
        })
        .collect()
}

fn status_text(status: &ConnectionState, texts: &Texts) -> String {
    match status {
        ConnectionState::LoggedOut => texts.get("status-signed-out"),
        ConnectionState::SigningIn => texts.get("status-signing-in"),
        ConnectionState::Connecting => texts.get("status-connecting"),
        ConnectionState::Online => texts.get("status-online"),
        ConnectionState::Reconnecting { attempt } => {
            texts.format("status-reconnecting", &[("attempt", (*attempt).into())])
        }
        ConnectionState::Offline => texts.get("status-offline"),
        ConnectionState::UpdateRequired => texts.get("status-update-required"),
    }
}

async fn fetch<T: DeserializeOwned>(
    http: Arc<dyn Http>,
    request: HttpRequest,
) -> Result<T, Failure> {
    let response = http.send(request).await.map_err(|e| {
        tracing::warn!(error = %e, "request failed");
        Failure::Other(Reason::Unreachable)
    })?;
    match response.status {
        200..=299 => serde_json::from_str(if response.body.is_empty() {
            "null"
        } else {
            &response.body
        })
        .map_err(|e| {
            tracing::warn!(error = %e, "could not decode a reply");
            Failure::Other(Reason::Unreadable)
        }),
        // A wrong password is a refusal, not an expired session.
        401 if serde_json::from_str::<ApiError>(&response.body)
            .is_ok_and(|e| e.code == ErrorCode::InvalidCredentials) =>
        {
            Err(Failure::Other(Reason::Code(ErrorCode::InvalidCredentials)))
        }
        401 => Err(Failure::Unauthorized),
        status => Err(Failure::Other(
            serde_json::from_str::<ApiError>(&response.body)
                .map_or(Reason::Status(status), |e| Reason::Code(e.code)),
        )),
    }
}
