//! Fake platform implementations driven by hand, so core tests are
//! deterministic: no threads, no network, no real time.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_core::{App, Config, Deps, Event, ViewModel};
use futures::channel::oneshot;
use futures::executor::LocalPool;
use futures::task::LocalSpawnExt;
use platform::memory::MemoryStore;
use platform::{
    BoxFuture, Clock, Http, HttpRequest, HttpResponse, Method, PlatformError, Result, Spawner,
};
use protocol::calendar::{CalendarEntry, CalendarResponse, CreateEntry, UpdateEntry};
use protocol::contact::{Contact, ContactFields, ContactsResponse, CreateContact, UpdateContact};
use protocol::household::{
    CreateHouseholdRequest, Household, HouseholdDetails, HouseholdsResponse, InvitePreview, Member,
    Role,
};
use protocol::inventory::{CreateItem, Item, ItemFields, ItemsResponse, UpdateItem};
use protocol::note::{CreateNote, Note, NotesResponse, UpdateNote};
use protocol::profile::{Picture, Profile, ProfileUpdate};
use protocol::rest::{
    ChannelsResponse, CreatedInvite, HistoryResponse, Invite, InvitesResponse, LoginResponse,
    RegistrationMode, SendRequest, ServerSettings, SessionResponse,
};
use protocol::task::{
    CheckTask, CreateTask, Repeat, SetTaskDone, Task, TaskSpace, TasksResponse, UpdateTask,
};
use protocol::{
    ApiError, Channel, ChannelId, ErrorCode, Message, MessageId, Sequenced, User, UserId, Uuid,
};

pub const GENERAL: ChannelId = ChannelId(1);
pub const RANDOM: ChannelId = ChannelId(2);

pub fn me() -> User {
    User {
        id: UserId(1),
        name: "ada".into(),
    }
}

pub fn message(seq: u64, channel: ChannelId, author: User, text: &str, nonce: Uuid) -> Message {
    Message {
        id: MessageId(seq),
        channel,
        author,
        text: text.into(),
        sent_at_ms: seq,
        nonce,
    }
}

#[derive(Default)]
struct FakeSpawner(Mutex<Vec<BoxFuture<'static, ()>>>);

impl Spawner for FakeSpawner {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        self.0.lock().unwrap().push(task);
    }
}

/// The current time and the sleepers waiting for later ones.
type Timers = (u64, Vec<(u64, oneshot::Sender<()>)>);

#[derive(Default)]
pub struct FakeClock {
    state: Mutex<Timers>,
}

impl FakeClock {
    fn advance(&self, by: Duration) {
        let mut state = self.state.lock().unwrap();
        state.0 += by.as_millis() as u64;
        let now = state.0;
        let (due, waiting): (Vec<_>, Vec<_>) = state.1.drain(..).partition(|(at, _)| *at <= now);
        state.1 = waiting;
        for (_, sender) in due {
            let _ = sender.send(());
        }
    }
}

impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.state.lock().unwrap().0
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let (sender, receiver) = oneshot::channel();
        let mut state = self.state.lock().unwrap();
        let at = state.0 + duration.as_millis() as u64;
        state.1.push((at, sender));
        Box::pin(async move {
            let _ = receiver.await;
        })
    }
}

/// Answers REST calls from a small in-memory model.
pub struct FakeHttp {
    pub requests: Mutex<Vec<HttpRequest>>,
    /// Messages served by the history endpoint.
    pub history: Mutex<Vec<Sequenced>>,
    /// Replaces every reply while set.
    pub force_status: Mutex<Option<u16>>,
    /// The body that goes with `force_status`.
    pub force_body: Mutex<String>,
    /// The session check fails with this status and error code while set.
    pub session_error: Mutex<Option<(u16, ErrorCode)>>,
    /// Sending a message fails with this status and error code while set.
    pub send_error: Mutex<Option<(u16, ErrorCode)>>,
    /// Whether the signed-in account is the admin, as the session says.
    pub session_admin: Mutex<bool>,
    /// Session checks wait for [`Harness::release_session`] while set.
    pub hold_session: Mutex<bool>,
    held: Mutex<Vec<(oneshot::Sender<HttpResponse>, HttpRequest)>>,
    /// The server settings, as the admin endpoint holds them.
    pub settings: Mutex<ServerSettings>,
    /// The open invites, as the admin endpoint lists them.
    pub invites: Mutex<Vec<Invite>>,
    /// The signed-in account's profile; complete unless a test says otherwise.
    pub profile: Mutex<Profile>,
    /// The signed-in account's households.
    pub households: Mutex<Vec<Household>>,
    /// The members of whichever household is read.
    pub members: Mutex<Vec<Member>>,
    /// The server's tasks, and what it knows about create keys.
    pub tasks: Mutex<FakeTasks>,
    /// The server's contacts.
    pub contacts: Mutex<FakeContacts>,
    /// The server's inventory.
    pub inventory: Mutex<FakeInventory>,
    /// The server's notes.
    pub notes: Mutex<FakeNotes>,
    /// The server's calendar entries.
    pub calendar: Mutex<FakeCalendar>,
    /// Every request fails to reach the server while set.
    pub unreachable: Mutex<bool>,
    /// The server takes requests, but the replies are lost while set.
    pub lose_replies: Mutex<bool>,
}

#[derive(Default)]
pub struct FakeContacts {
    pub list: Vec<Contact>,
    keys: Vec<(Uuid, u64)>,
    pub head: u64,
}

impl FakeContacts {
    /// A change made by someone else.
    pub fn put(&mut self, name: &str, space: TaskSpace) -> Contact {
        self.head += 1;
        let contact = Contact {
            id: self.list.len() as u64 + 100,
            space,
            fields: ContactFields {
                name: name.into(),
                ..ContactFields::default()
            },
            deleted: false,
            version: self.head,
        };
        self.list.push(contact.clone());
        contact
    }
}

#[derive(Default)]
pub struct FakeInventory {
    pub list: Vec<Item>,
    keys: Vec<(Uuid, u64)>,
    pub head: u64,
}

impl FakeInventory {
    /// A change made by someone else.
    pub fn put(&mut self, name: &str, space: TaskSpace) -> Item {
        self.head += 1;
        let item = Item {
            id: self.list.len() as u64 + 100,
            space,
            fields: ItemFields {
                name: name.into(),
                quantity: 1,
                ..ItemFields::default()
            },
            deleted: false,
            version: self.head,
        };
        self.list.push(item.clone());
        item
    }
}

#[derive(Default)]
pub struct FakeNotes {
    pub list: Vec<Note>,
    keys: Vec<(Uuid, u64)>,
    pub head: u64,
}

impl FakeNotes {
    /// A change made by someone else.
    pub fn put(&mut self, title: Option<&str>, text: Option<&str>, created: u64) -> Note {
        self.head += 1;
        let note = Note {
            id: self.list.len() as u64 + 100,
            space: TaskSpace::Personal,
            title: title.map(str::to_owned),
            text: text.map(str::to_owned),
            created,
            deleted: false,
            version: self.head,
        };
        self.list.push(note.clone());
        note
    }
}

#[derive(Default)]
pub struct FakeTasks {
    pub list: Vec<Task>,
    keys: Vec<(Uuid, u64)>,
    pub head: u64,
}

impl FakeTasks {
    /// A change made by someone else.
    pub fn put(&mut self, title: &str, space: TaskSpace, due: Option<&str>) -> Task {
        self.head += 1;
        let task = Task {
            id: self.list.len() as u64 + 100,
            space,
            title: title.into(),
            note: None,
            due: due.map(str::to_owned),
            assignee: None,
            done: false,
            repeat: None,
            deleted: false,
            version: self.head,
        };
        self.list.push(task.clone());
        task
    }

    /// A recurring task made by someone else, last checked on `checked`.
    pub fn put_routine(&mut self, title: &str, every_days: u16, checked: Option<&str>) -> Task {
        let mut task = self.put(title, TaskSpace::Personal, None);
        task.repeat = Some(Repeat {
            kind: protocol::task::RepeatKind::Plant,
            every_days,
            checked: checked.map(str::to_owned),
            previous: None,
        });
        *self.list.last_mut().unwrap() = task.clone();
        task
    }
}

#[derive(Default)]
pub struct FakeCalendar {
    pub list: Vec<CalendarEntry>,
    keys: Vec<(Uuid, u64)>,
    pub head: u64,
}

impl FakeCalendar {
    /// An entry made by someone else, in a household.
    pub fn put(&mut self, owner: u64, title: &str, color: &str, day: &str) -> CalendarEntry {
        self.head += 1;
        let entry = CalendarEntry {
            id: self.list.len() as u64 + 100,
            space: TaskSpace::Household(7),
            owner: UserId(owner),
            title: title.into(),
            color: color.into(),
            day: day.into(),
            deleted: false,
            version: self.head,
        };
        self.list.push(entry.clone());
        entry
    }
}

pub fn household(id: u64, name: &str, role: Role) -> Household {
    Household {
        id,
        name: name.into(),
        role,
        members: vec![
            Member {
                id: UserId(2),
                name: "bo".into(),
                role: Role::Owner,
            },
            Member {
                id: UserId(1),
                name: "ada".into(),
                role: Role::Member,
            },
        ],
    }
}

pub fn complete_profile() -> Profile {
    Profile {
        handle: Some("ada".into()),
        first_name: Some("Ada".into()),
        ..Profile::default()
    }
}

impl Default for FakeHttp {
    fn default() -> Self {
        Self {
            requests: Mutex::default(),
            history: Mutex::default(),
            force_status: Mutex::default(),
            force_body: Mutex::default(),
            session_error: Mutex::default(),
            send_error: Mutex::default(),
            session_admin: Mutex::new(true),
            hold_session: Mutex::default(),
            held: Mutex::default(),
            settings: Mutex::new(ServerSettings {
                registration: RegistrationMode::Invite,
            }),
            invites: Mutex::default(),
            profile: Mutex::new(complete_profile()),
            households: Mutex::default(),
            members: Mutex::default(),
            tasks: Mutex::default(),
            contacts: Mutex::default(),
            inventory: Mutex::default(),
            notes: Mutex::default(),
            calendar: Mutex::default(),
            unreachable: Mutex::default(),
            lose_replies: Mutex::default(),
        }
    }
}

impl FakeHttp {
    pub fn reply(&self, request: &HttpRequest) -> HttpResponse {
        if let Some(status) = *self.force_status.lock().unwrap() {
            return HttpResponse {
                status,
                body: self.force_body.lock().unwrap().clone(),
            };
        }
        let path = request.url.strip_prefix("http://test").unwrap();
        let failure = |status, code| HttpResponse {
            status,
            body: serde_json::to_string(&ApiError {
                code,
                message: String::new(),
            })
            .unwrap(),
        };
        if path.starts_with("/api/session") {
            if let Some((status, code)) = *self.session_error.lock().unwrap() {
                return failure(status, code);
            }
            return HttpResponse {
                status: 200,
                body: serde_json::to_string(&SessionResponse {
                    user: me(),
                    is_admin: *self.session_admin.lock().unwrap(),
                })
                .unwrap(),
            };
        }
        if request.method == Method::Post
            && path.starts_with("/api/channels/")
            && path.ends_with("/messages")
        {
            if let Some((status, code)) = *self.send_error.lock().unwrap() {
                return failure(status, code);
            }
            let channel: u64 = path.split('/').nth(3).unwrap().parse().unwrap();
            let SendRequest { text, nonce } =
                serde_json::from_str(request.json_body.as_deref().unwrap()).unwrap();
            let mut history = self.history.lock().unwrap();
            let sent = match history
                .iter()
                .find(|item| item.msg.author.id == me().id && item.msg.nonce == nonce)
            {
                Some(first) => first.clone(),
                None => {
                    let seq = history.iter().map(|item| item.seq).max().unwrap_or(0) + 1;
                    let created = Sequenced {
                        seq,
                        msg: message(seq, ChannelId(channel), me(), &text, nonce),
                    };
                    history.push(created.clone());
                    created
                }
            };
            return HttpResponse {
                status: 200,
                body: serde_json::to_string(&sent).unwrap(),
            };
        }
        let body = if path == "/api/login" || path == "/api/register" {
            serde_json::to_string(&LoginResponse {
                token: "secret".into(),
                user: me(),
                is_admin: true,
            })
        } else if path == "/api/password" || path == "/api/logout" {
            Ok(String::new())
        } else if path == "/api/admin/settings" {
            let mut settings = self.settings.lock().unwrap();
            if request.method == Method::Put {
                let body = request.json_body.as_deref().unwrap();
                *settings = serde_json::from_str(body).unwrap();
            }
            serde_json::to_string(&*settings)
        } else if path == "/api/invite" {
            Ok(String::new())
        } else if path.starts_with("/api/admin/invites") {
            let mut invites = self.invites.lock().unwrap();
            match request.method {
                Method::Post => {
                    let invite = Invite {
                        id: invites.len() as u64 + 1,
                        created_at_ms: 0,
                        expires_at_ms: 86_400_000,
                    };
                    invites.insert(0, invite.clone());
                    serde_json::to_string(&CreatedInvite {
                        token: "fresh".into(),
                        invite,
                    })
                }
                Method::Delete => {
                    let id: u64 = path.rsplit('/').next().unwrap().parse().unwrap();
                    invites.retain(|invite| invite.id != id);
                    Ok(String::new())
                }
                _ => serde_json::to_string(&InvitesResponse {
                    invites: invites.clone(),
                }),
            }
        } else if path == "/api/profile" {
            let mut profile = self.profile.lock().unwrap();
            if request.method == Method::Post {
                let body = request.json_body.as_deref().unwrap();
                apply(&mut profile, serde_json::from_str(body).unwrap());
            }
            serde_json::to_string(&*profile)
        } else if path == "/api/profile/picture" {
            let mut profile = self.profile.lock().unwrap();
            match request.method {
                Method::Put => profile.picture = Some(7),
                Method::Delete => profile.picture = None,
                _ => {}
            }
            if request.method == Method::Get {
                serde_json::to_string(&Picture {
                    data: "iVBORw0KGgo=".into(),
                })
            } else {
                serde_json::to_string(&*profile)
            }
        } else if path == "/api/household-invite" {
            serde_json::to_string(&InvitePreview {
                household: "Maple Street".into(),
                invited_by: "bo".into(),
                registration_open: false,
            })
        } else if path == "/api/household-invite/accept" {
            let joined = household(7, "Maple Street", Role::Member);
            self.households.lock().unwrap().push(joined.clone());
            serde_json::to_string(&joined)
        } else if path == "/api/households" {
            let mut households = self.households.lock().unwrap();
            if request.method == Method::Post {
                let body = request.json_body.as_deref().unwrap();
                let asked: CreateHouseholdRequest = serde_json::from_str(body).unwrap();
                let id = households.len() as u64 + 1;
                let created = household(id, &asked.name, Role::Owner);
                households.push(created.clone());
                serde_json::to_string(&created)
            } else {
                serde_json::to_string(&HouseholdsResponse {
                    households: households.clone(),
                })
            }
        } else if path.starts_with("/api/households/") {
            let id: u64 = path.split('/').nth(3).unwrap().parse().unwrap();
            if path.contains("/invites") {
                match request.method {
                    Method::Post => serde_json::to_string(&CreatedInvite {
                        token: "fresh".into(),
                        invite: Invite {
                            id: 1,
                            created_at_ms: 0,
                            expires_at_ms: 86_400_000,
                        },
                    }),
                    _ => Ok(String::new()),
                }
            } else if request.method == Method::Delete {
                let user: u64 = path.rsplit('/').next().unwrap().parse().unwrap();
                self.members.lock().unwrap().retain(|m| m.id.0 != user);
                if user == me().id.0 {
                    self.households.lock().unwrap().retain(|h| h.id != id);
                }
                Ok(String::new())
            } else {
                let households = self.households.lock().unwrap();
                let Some(found) = households.iter().find(|h| h.id == id) else {
                    return HttpResponse {
                        status: 404,
                        body: r#"{"code":"not_found","message":""}"#.into(),
                    };
                };
                serde_json::to_string(&HouseholdDetails {
                    household: found.clone(),
                    members: self.members.lock().unwrap().clone(),
                    invites: Vec::new(),
                })
            }
        } else if path.starts_with("/api/contacts") {
            return self.contacts_reply(request, path);
        } else if path.starts_with("/api/items") {
            return self.items_reply(request, path);
        } else if path.starts_with("/api/notes") {
            return self.notes_reply(request, path);
        } else if path.starts_with("/api/calendar") {
            return self.calendar_reply(request, path);
        } else if path.starts_with("/api/tasks") {
            return self.tasks_reply(request, path);
        } else if path == "/api/channels" {
            serde_json::to_string(&ChannelsResponse {
                channels: vec![
                    Channel {
                        id: GENERAL,
                        name: "general".into(),
                    },
                    Channel {
                        id: RANDOM,
                        name: "random".into(),
                    },
                ],
            })
        } else {
            serde_json::to_string(&self.page(path))
        };
        HttpResponse {
            status: 200,
            body: body.unwrap(),
        }
    }

    /// The contact endpoints, as the server answers them.
    fn contacts_reply(&self, request: &HttpRequest, path: &str) -> HttpResponse {
        let mut contacts = self.contacts.lock().unwrap();
        let ok = |contact: &Contact| HttpResponse {
            status: 200,
            body: serde_json::to_string(contact).unwrap(),
        };
        let missing = || HttpResponse {
            status: 404,
            body: r#"{"code":"not_found","message":""}"#.into(),
        };
        let body = request.json_body.as_deref().unwrap_or_default();
        let id = path
            .rsplit('/')
            .next()
            .and_then(|id| id.parse::<u64>().ok());
        match request.method {
            Method::Post => {
                let new: CreateContact = serde_json::from_str(body).unwrap();
                if let Some((_, id)) = contacts.keys.iter().find(|(key, _)| *key == new.key) {
                    return ok(contacts.list.iter().find(|c| c.id == *id).unwrap());
                }
                contacts.head += 1;
                let contact = Contact {
                    id: contacts.list.len() as u64 + 100,
                    space: new.space,
                    fields: new.fields,
                    deleted: false,
                    version: contacts.head,
                };
                contacts.list.push(contact.clone());
                contacts.keys.push((new.key, contact.id));
                ok(&contact)
            }
            Method::Put => {
                let update: UpdateContact = serde_json::from_str(body).unwrap();
                contacts.head += 1;
                let head = contacts.head;
                match contacts
                    .list
                    .iter_mut()
                    .find(|c| Some(c.id) == id && !c.deleted)
                {
                    Some(contact) => {
                        contact.fields = update.fields;
                        contact.version = head;
                        ok(&contact.clone())
                    }
                    None => missing(),
                }
            }
            Method::Delete => {
                contacts.head += 1;
                let head = contacts.head;
                match contacts.list.iter_mut().find(|c| Some(c.id) == id) {
                    Some(contact) => {
                        contact.fields = ContactFields::default();
                        contact.deleted = true;
                        contact.version = head;
                        ok(&contact.clone())
                    }
                    None => missing(),
                }
            }
            Method::Get => {
                let since: u64 = path
                    .split_once("since=")
                    .map_or(0, |(_, n)| n.parse().unwrap());
                let list: Vec<Contact> = contacts
                    .list
                    .iter()
                    .filter(|c| c.version > since)
                    .cloned()
                    .collect();
                HttpResponse {
                    status: 200,
                    body: serde_json::to_string(&ContactsResponse {
                        contacts: list,
                        head: contacts.head,
                    })
                    .unwrap(),
                }
            }
        }
    }

    /// The inventory endpoints, as the server answers them.
    fn items_reply(&self, request: &HttpRequest, path: &str) -> HttpResponse {
        let mut stock = self.inventory.lock().unwrap();
        let ok = |item: &Item| HttpResponse {
            status: 200,
            body: serde_json::to_string(item).unwrap(),
        };
        let missing = || HttpResponse {
            status: 404,
            body: r#"{"code":"not_found","message":""}"#.into(),
        };
        let body = request.json_body.as_deref().unwrap_or_default();
        let id = path
            .rsplit('/')
            .next()
            .and_then(|id| id.parse::<u64>().ok());
        match request.method {
            Method::Post => {
                let new: CreateItem = serde_json::from_str(body).unwrap();
                if let Some((_, id)) = stock.keys.iter().find(|(key, _)| *key == new.key) {
                    return ok(stock.list.iter().find(|i| i.id == *id).unwrap());
                }
                stock.head += 1;
                let item = Item {
                    id: stock.list.len() as u64 + 100,
                    space: new.space,
                    fields: new.fields,
                    deleted: false,
                    version: stock.head,
                };
                stock.list.push(item.clone());
                stock.keys.push((new.key, item.id));
                ok(&item)
            }
            Method::Put => {
                let update: UpdateItem = serde_json::from_str(body).unwrap();
                stock.head += 1;
                let head = stock.head;
                match stock
                    .list
                    .iter_mut()
                    .find(|i| Some(i.id) == id && !i.deleted)
                {
                    Some(item) => {
                        item.fields = update.fields;
                        item.version = head;
                        ok(&item.clone())
                    }
                    None => missing(),
                }
            }
            Method::Delete => {
                stock.head += 1;
                let head = stock.head;
                match stock.list.iter_mut().find(|i| Some(i.id) == id) {
                    Some(item) => {
                        item.fields = ItemFields::default();
                        item.deleted = true;
                        item.version = head;
                        ok(&item.clone())
                    }
                    None => missing(),
                }
            }
            Method::Get => {
                let since: u64 = path
                    .split_once("since=")
                    .map_or(0, |(_, n)| n.parse().unwrap());
                let list: Vec<Item> = stock
                    .list
                    .iter()
                    .filter(|i| i.version > since)
                    .cloned()
                    .collect();
                HttpResponse {
                    status: 200,
                    body: serde_json::to_string(&ItemsResponse {
                        items: list,
                        head: stock.head,
                    })
                    .unwrap(),
                }
            }
        }
    }

    /// The note endpoints, as the server answers them.
    fn notes_reply(&self, request: &HttpRequest, path: &str) -> HttpResponse {
        let mut notes = self.notes.lock().unwrap();
        let ok = |note: &Note| HttpResponse {
            status: 200,
            body: serde_json::to_string(note).unwrap(),
        };
        let body = request.json_body.as_deref().unwrap_or_default();
        let missing = || HttpResponse {
            status: 404,
            body: r#"{"code":"not_found","message":""}"#.into(),
        };
        match request.method {
            Method::Post => {
                let new: CreateNote = serde_json::from_str(body).unwrap();
                if let Some((_, id)) = notes.keys.iter().find(|(key, _)| *key == new.key) {
                    return ok(notes.list.iter().find(|n| n.id == *id).unwrap());
                }
                notes.head += 1;
                let note = Note {
                    id: notes.list.len() as u64 + 100,
                    space: new.space,
                    title: new.title,
                    text: new.text,
                    created: new.created,
                    deleted: false,
                    version: notes.head,
                };
                notes.list.push(note.clone());
                notes.keys.push((new.key, note.id));
                ok(&note)
            }
            Method::Put | Method::Delete => {
                let id: u64 = path.rsplit('/').next().unwrap().parse().unwrap();
                notes.head += 1;
                let head = notes.head;
                let Some(note) = notes.list.iter_mut().find(|n| n.id == id && !n.deleted) else {
                    return missing();
                };
                if request.method == Method::Delete {
                    note.title = None;
                    note.text = None;
                    note.deleted = true;
                } else {
                    let to: UpdateNote = serde_json::from_str(body).unwrap();
                    note.title = to.title;
                    note.text = to.text;
                }
                note.version = head;
                ok(&note.clone())
            }
            _ => {
                let since: u64 = path
                    .split_once("since=")
                    .map_or(0, |(_, n)| n.parse().unwrap());
                HttpResponse {
                    status: 200,
                    body: serde_json::to_string(&NotesResponse {
                        notes: notes
                            .list
                            .iter()
                            .filter(|n| n.version > since)
                            .cloned()
                            .collect(),
                        head: notes.head,
                    })
                    .unwrap(),
                }
            }
        }
    }

    /// The calendar endpoints, as the server answers them.
    fn calendar_reply(&self, request: &HttpRequest, path: &str) -> HttpResponse {
        let mut calendar = self.calendar.lock().unwrap();
        let ok = |entry: &CalendarEntry| HttpResponse {
            status: 200,
            body: serde_json::to_string(entry).unwrap(),
        };
        let not_found = || HttpResponse {
            status: 404,
            body: r#"{"code":"not_found","message":""}"#.into(),
        };
        let body = request.json_body.as_deref().unwrap_or_default();
        let id = || -> u64 { path.rsplit('/').next().unwrap().parse().unwrap() };
        match request.method {
            Method::Post => {
                let new: CreateEntry = serde_json::from_str(body).unwrap();
                if let Some((_, id)) = calendar.keys.iter().find(|(key, _)| *key == new.key) {
                    return ok(calendar.list.iter().find(|e| e.id == *id).unwrap());
                }
                calendar.head += 1;
                let entry = CalendarEntry {
                    id: calendar.list.len() as u64 + 100,
                    space: new.space,
                    owner: me().id,
                    title: new.title,
                    color: new.color,
                    day: new.day,
                    deleted: false,
                    version: calendar.head,
                };
                calendar.list.push(entry.clone());
                calendar.keys.push((new.key, entry.id));
                ok(&entry)
            }
            Method::Put => {
                let to: UpdateEntry = serde_json::from_str(body).unwrap();
                calendar.head += 1;
                let head = calendar.head;
                match calendar.list.iter_mut().find(|e| e.id == id()) {
                    Some(entry) => {
                        entry.title = to.title;
                        entry.color = to.color;
                        entry.day = to.day;
                        entry.version = head;
                        ok(&entry.clone())
                    }
                    None => not_found(),
                }
            }
            Method::Delete => {
                calendar.head += 1;
                let head = calendar.head;
                match calendar.list.iter_mut().find(|e| e.id == id()) {
                    Some(entry) => {
                        entry.deleted = true;
                        entry.title.clear();
                        entry.version = head;
                        ok(&entry.clone())
                    }
                    None => not_found(),
                }
            }
            _ => {
                let since: u64 = path
                    .split_once("since=")
                    .map_or(0, |(_, n)| n.parse().unwrap());
                let entries = calendar
                    .list
                    .iter()
                    .filter(|e| e.version > since)
                    .cloned()
                    .collect();
                HttpResponse {
                    status: 200,
                    body: serde_json::to_string(&CalendarResponse {
                        entries,
                        head: calendar.head,
                    })
                    .unwrap(),
                }
            }
        }
    }

    /// The task endpoints, as the server answers them.
    fn tasks_reply(&self, request: &HttpRequest, path: &str) -> HttpResponse {
        // Every task endpoint wants a session, as on the server.
        if request.bearer.is_none() {
            return HttpResponse {
                status: 401,
                body: r#"{"code":"unauthorized","message":""}"#.into(),
            };
        }
        let mut tasks = self.tasks.lock().unwrap();
        let ok = |task: &Task| HttpResponse {
            status: 200,
            body: serde_json::to_string(task).unwrap(),
        };
        let body = request.json_body.as_deref().unwrap_or_default();
        let id: Option<u64> = path
            .strip_prefix("/api/tasks/")
            .and_then(|rest| rest.split('/').next())
            .and_then(|id| id.parse().ok());
        let missing = || HttpResponse {
            status: 404,
            body: r#"{"code":"not_found","message":""}"#.into(),
        };
        // Changes to one task: check, edit, delete.
        if let Some(id) = id
            && request.method != Method::Get
            && (path.ends_with("/check")
                || path.ends_with("/edit")
                || request.method == Method::Delete)
        {
            tasks.head += 1;
            let head = tasks.head;
            let Some(task) = tasks.list.iter_mut().find(|t| t.id == id) else {
                return missing();
            };
            if path.ends_with("/check") {
                let check: CheckTask = serde_json::from_str(body).unwrap();
                let repeat = task.repeat.as_mut().unwrap();
                match check.day {
                    Some(day) if repeat.checked.as_deref() != Some(day.as_str()) => {
                        repeat.previous = repeat.checked.take();
                        repeat.checked = Some(day);
                    }
                    Some(_) => {}
                    None => repeat.checked = repeat.previous.take(),
                }
            } else if path.ends_with("/edit") {
                let update: UpdateTask = serde_json::from_str(body).unwrap();
                task.title = update.title;
                task.note = update.note;
                if let (Some(new), Some(repeat)) = (update.repeat, task.repeat.as_mut()) {
                    repeat.kind = new.kind;
                    repeat.every_days = new.every_days;
                }
            } else {
                task.deleted = true;
            }
            task.version = head;
            return ok(&task.clone());
        }
        match request.method {
            Method::Post => {
                let new: CreateTask = serde_json::from_str(body).unwrap();
                if let Some((_, id)) = tasks.keys.iter().find(|(key, _)| *key == new.key) {
                    let found = tasks.list.iter().find(|t| t.id == *id).unwrap();
                    return ok(found);
                }
                if new.title.trim().is_empty() {
                    return HttpResponse {
                        status: 400,
                        body: r#"{"code":"invalid_name","message":""}"#.into(),
                    };
                }
                tasks.head += 1;
                let task = Task {
                    id: tasks.list.len() as u64 + 100,
                    space: new.space,
                    title: new.title,
                    note: new.note,
                    due: new.due,
                    assignee: new.assignee,
                    done: false,
                    repeat: new.repeat.map(|r| Repeat {
                        kind: r.kind,
                        every_days: r.every_days,
                        checked: None,
                        previous: None,
                    }),
                    deleted: false,
                    version: tasks.head,
                };
                tasks.list.push(task.clone());
                tasks.keys.push((new.key, task.id));
                ok(&task)
            }
            Method::Put => {
                let id: u64 = path.rsplit('/').next().unwrap().parse().unwrap();
                let set: SetTaskDone = serde_json::from_str(body).unwrap();
                tasks.head += 1;
                let head = tasks.head;
                match tasks.list.iter_mut().find(|t| t.id == id) {
                    Some(task) => {
                        task.done = set.done;
                        task.version = head;
                        ok(&task.clone())
                    }
                    None => HttpResponse {
                        status: 404,
                        body: r#"{"code":"not_found","message":""}"#.into(),
                    },
                }
            }
            _ => {
                let since: u64 = path
                    .split_once("since=")
                    .map_or(0, |(_, n)| n.parse().unwrap());
                let list: Vec<Task> = tasks
                    .list
                    .iter()
                    .filter(|t| t.version > since)
                    .cloned()
                    .collect();
                HttpResponse {
                    status: 200,
                    body: serde_json::to_string(&TasksResponse {
                        tasks: list,
                        head: tasks.head,
                    })
                    .unwrap(),
                }
            }
        }
    }

    /// Serves `/api/channels/{id}/messages?limit=..&before=..`.
    fn page(&self, path: &str) -> HistoryResponse {
        let (route, query) = path.split_once('?').unwrap();
        let channel: u64 = route.split('/').nth(3).unwrap().parse().unwrap();
        let param = |name: &str| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.parse::<u64>().unwrap())
        };
        let limit = param("limit").unwrap() as usize;
        let before = param("before").unwrap_or(u64::MAX);
        let mut matching: Vec<Sequenced> = self
            .history
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.msg.channel.0 == channel && m.seq < before)
            .cloned()
            .collect();
        let has_more = matching.len() > limit;
        matching.drain(..matching.len().saturating_sub(limit));
        HistoryResponse {
            messages: matching,
            has_more,
        }
    }
}

impl Http for FakeHttp {
    fn send(&self, request: HttpRequest) -> BoxFuture<'static, Result<HttpResponse>> {
        if *self.unreachable.lock().unwrap() {
            return Box::pin(async { Err(PlatformError::Network("unreachable".into())) });
        }
        let response = self.reply(&request);
        if request.url.contains("/api/session") && *self.hold_session.lock().unwrap() {
            let (sender, receiver) = oneshot::channel();
            self.held.lock().unwrap().push((sender, request.clone()));
            self.requests.lock().unwrap().push(request);
            return Box::pin(async move {
                receiver
                    .await
                    .map_err(|_| PlatformError::Network("dropped".into()))
            });
        }
        self.requests.lock().unwrap().push(request);
        let lost = *self.lose_replies.lock().unwrap();
        Box::pin(async move {
            if lost {
                Err(PlatformError::Network("reply lost".into()))
            } else {
                Ok(response)
            }
        })
    }
}

/// Changes a profile as the server does.
fn apply(profile: &mut Profile, change: ProfileUpdate) {
    for (field, value) in [
        (&mut profile.handle, change.handle),
        (&mut profile.first_name, change.first_name),
        (&mut profile.middle_name, change.middle_name),
        (&mut profile.surname, change.surname),
        (&mut profile.birthday, change.birthday),
        (&mut profile.language, change.language),
        (&mut profile.format_locale, change.format_locale),
        (&mut profile.currency, change.currency),
        (&mut profile.first_weekday, change.first_weekday),
    ] {
        if let Some(value) = value {
            *field = (!value.is_empty()).then_some(value);
        }
    }
}

pub struct Harness {
    pub app: App,
    pub http: Arc<FakeHttp>,
    pub clock: Arc<FakeClock>,
    pub store: MemoryStore,
    pub keychain: MemoryStore,
    spawner: Arc<FakeSpawner>,
    pool: LocalPool,
}

pub fn config() -> Config {
    Config {
        poll_interval: Duration::from_secs(10),
        backoff_base: Duration::from_secs(1),
        backoff_max: Duration::from_secs(8),
        page_size: 3,
        ..Config::new("http://test/")
    }
}

impl Harness {
    pub fn new() -> Self {
        Self::with(config(), MemoryStore::default())
    }

    pub fn with(config: Config, keychain: MemoryStore) -> Self {
        Self::with_stores(config, keychain, MemoryStore::default())
    }

    pub fn with_stores(config: Config, keychain: MemoryStore, store: MemoryStore) -> Self {
        let http = Arc::new(FakeHttp::default());
        let clock = Arc::new(FakeClock::default());
        let spawner = Arc::new(FakeSpawner::default());
        let app = App::new(
            Deps {
                http: http.clone(),
                storage: Arc::new(store.clone()),
                keychain: Arc::new(keychain.clone()),
                clock: clock.clone(),
                spawner: spawner.clone(),
            },
            config,
        );
        let mut harness = Self {
            app,
            http,
            clock,
            store,
            keychain,
            spawner,
            pool: LocalPool::new(),
        };
        harness.settle();
        harness
    }

    /// Runs every task until nothing can make progress.
    pub fn settle(&mut self) {
        loop {
            let tasks: Vec<_> = self.spawner.0.lock().unwrap().drain(..).collect();
            let idle = tasks.is_empty();
            for task in tasks {
                self.pool.spawner().spawn_local(task).unwrap();
            }
            self.pool.run_until_stalled();
            if idle && self.spawner.0.lock().unwrap().is_empty() {
                break;
            }
        }
    }

    pub fn dispatch(&mut self, event: Event) {
        self.app.dispatch(event);
        self.settle();
    }

    pub fn advance(&mut self, by: Duration) {
        self.clock.advance(by);
        self.settle();
    }

    pub fn view(&self) -> ViewModel {
        self.app.view()
    }

    /// How many times the client has asked the server about its session.
    pub fn session_checks(&self) -> usize {
        self.http
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.url.contains("/api/session"))
            .count()
    }

    /// The messages the client has sent, with the nonce of each attempt.
    pub fn sent(&self) -> Vec<(String, Uuid)> {
        self.http
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.method == Method::Post && request.url.ends_with("/messages"))
            .map(|request| {
                let SendRequest { text, nonce } =
                    serde_json::from_str(request.json_body.as_deref().unwrap()).unwrap();
                (text, nonce)
            })
            .collect()
    }

    /// Answers the session checks held back, and stops holding them.
    pub fn release_session(&mut self) {
        *self.http.hold_session.lock().unwrap() = false;
        let held: Vec<_> = self.http.held.lock().unwrap().drain(..).collect();
        for (sender, request) in held {
            // Answered as the server stands now.
            let _ = sender.send(self.http.reply(&request));
        }
        self.settle();
    }

    /// The server can no longer be reached.
    pub fn server_down(&mut self) {
        *self.http.unreachable.lock().unwrap() = true;
    }

    pub fn server_up(&mut self) {
        *self.http.unreachable.lock().unwrap() = false;
    }

    /// Another device changed a task; the client finds it at its next tick.
    pub fn server_has_task(&mut self, mut task: Task) {
        {
            let mut tasks = self.http.tasks.lock().unwrap();
            tasks.head += 1;
            task.version = tasks.head;
            tasks.list.retain(|t| t.id != task.id);
            tasks.list.push(task);
        }
        self.tick();
    }

    pub fn server_has_contact(&mut self, mut contact: Contact) {
        {
            let mut contacts = self.http.contacts.lock().unwrap();
            contacts.head += 1;
            contact.version = contacts.head;
            contacts.list.retain(|c| c.id != contact.id);
            contacts.list.push(contact);
        }
        self.tick();
    }

    pub fn server_has_note(&mut self, mut note: Note) {
        {
            let mut notes = self.http.notes.lock().unwrap();
            notes.head += 1;
            note.version = notes.head;
            notes.list.retain(|n| n.id != note.id);
            notes.list.push(note);
        }
        self.tick();
    }

    pub fn server_has_entry(&mut self, mut entry: CalendarEntry) {
        {
            let mut calendar = self.http.calendar.lock().unwrap();
            calendar.head += 1;
            entry.version = calendar.head;
            calendar.list.retain(|e| e.id != entry.id);
            calendar.list.push(entry);
        }
        self.tick();
    }

    /// Lets one polling interval pass.
    pub fn tick(&mut self) {
        let interval = config().poll_interval;
        self.advance(interval);
    }

    /// Someone else sent a message, which the client finds at its next tick.
    pub fn message_arrives(&mut self, seq: u64, channel: ChannelId, text: &str) {
        self.http.history.lock().unwrap().push(Sequenced {
            seq,
            msg: message(
                seq,
                channel,
                User {
                    id: UserId(2),
                    name: "bob".into(),
                },
                text,
                Uuid::from_u128(seq.into()),
            ),
        });
        self.tick();
    }

    /// Signs in and completes the session check.
    pub fn online(&mut self) {
        self.dispatch(Event::Login {
            email: "ada@example.org".into(),
            password: "correct horse".into(),
        });
    }
}
