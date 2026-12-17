use crate::protocol::calendar::{CalendarEntry, CalendarResponse, CreateEntry, UpdateEntry};
use crate::protocol::contact::{Contact, ContactFields, ContactsResponse, CreateContact};
use crate::protocol::household::{Household, HouseholdDetails, Member, Role};
use crate::protocol::inventory::{CreateItem, Item, ItemFields, ItemsResponse};
use crate::protocol::note::{CreateNote, Note, NotesResponse, UpdateNote};
use crate::protocol::profile::{Profile, ProfileUpdate};
use crate::protocol::rest::{Invite, RegistrationMode};
use crate::protocol::task::{
    CreateTask, Repeat, RepeatKind, Task, TaskSpace, TasksResponse, UpdateTask,
};
use crate::protocol::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId, Uuid};
use laravel::db::sqlx::postgres::{PgQueryResult, PgRow};
use laravel::db::sqlx::{AssertSqlSafe, Postgres, Row};
use laravel::db::{self, Connection, Query, Transaction};

use super::{
    Account, ContactChange, EntryChange, Inserted, InviteProblem, ItemChange, NewMessage,
    NoteChange, Offer, Result, StoreError, TaskChange,
};

mod admin;
mod avatar;
mod battles;
mod bills;
mod boosts;
mod documents;
mod house;
mod hub;
mod hub_league;
mod hub_pvp;
mod hub_social;
mod hub_world;
mod imports;
mod meals;
mod money;
mod online;
mod pantry;
mod quests;
mod receipts;
mod recipes;
mod shopping;
mod wishlist;
mod world;

pub use battles::{PlayedTurn, StoredBattle};
pub use hub::StoredInstance;
pub use hub_league::{ClosedHousehold, LeagueEntry};
pub use hub_pvp::{BoardRow, NewDuel, Rating, StoredDuel, StoredTeam};
pub use hub_social::StoredTrade;
pub use hub_world::{StoredEvent, StoredRaid};
pub use imports::ClaimedImport;
pub use online::{HubPlayer, OnlinePerson, StoredConnection, WeekCounts};
pub use receipts::ReceiptToRead;

/// Storage in Postgres, through Laravel's default connection, so that every
/// query of a request or a test joins its transaction. The schema is in
/// `database/migrations`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Repository;

type Tx<'a> = Transaction<'a, Postgres>;

fn conn() -> Result<Connection<Postgres>> {
    Ok(db::default_connection_for::<Postgres>()?)
}

impl From<laravel::Error> for StoreError {
    fn from(error: laravel::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

impl From<laravel::db::sqlx::Error> for StoreError {
    fn from(error: laravel::db::sqlx::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

/// The ways a query ends that the SQL in this file relies on, with Laravel's
/// errors turned into [`StoreError`]s.
trait Fetch: Sized {
    async fn fetch_one(self) -> laravel::Result<PgRow>;
    async fn fetch_optional(self) -> laravel::Result<Option<PgRow>>;
    async fn fetch_all(self) -> laravel::Result<Vec<PgRow>>;
    async fn execute(self) -> laravel::Result<PgQueryResult>;
}

impl Fetch for Query<'_, Postgres> {
    async fn fetch_one(self) -> laravel::Result<PgRow> {
        self.select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("the query returned no row"))
    }

    async fn fetch_optional(self) -> laravel::Result<Option<PgRow>> {
        self.select_one().await
    }

    async fn fetch_all(self) -> laravel::Result<Vec<PgRow>> {
        self.select().await
    }

    async fn execute(self) -> laravel::Result<PgQueryResult> {
        self.statement().await
    }
}

/// Sequence numbers and ids are non-negative, so these casts are lossless.
fn to_db(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_db(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

fn sequenced(row: &PgRow) -> core::result::Result<Sequenced, laravel::db::sqlx::Error> {
    let seq = from_db(row.try_get("seq")?);
    Ok(Sequenced {
        seq,
        msg: Message {
            id: MessageId(seq),
            channel: ChannelId(from_db(row.try_get("channel_id")?)),
            author: User {
                id: UserId(from_db(row.try_get("author_id")?)),
                name: row.try_get("author_name")?,
            },
            text: row.try_get("body")?,
            sent_at_ms: from_db(row.try_get("sent_at_ms")?),
            nonce: row.try_get("nonce")?,
        },
    })
}

fn account(row: &PgRow) -> core::result::Result<Account, laravel::db::sqlx::Error> {
    Ok(Account {
        user: User {
            id: UserId(from_db(row.try_get("id")?)),
            name: row.try_get("name")?,
        },
        is_admin: row.try_get("is_admin")?,
    })
}

/// The columns of an [`Invite`], with times in Unix milliseconds.
const INVITE: &str = "id,
        (extract(epoch FROM created_at) * 1000)::bigint AS created_ms,
        (extract(epoch FROM expires_at) * 1000)::bigint AS expires_ms";

fn invite(row: &PgRow) -> core::result::Result<Invite, laravel::db::sqlx::Error> {
    Ok(Invite {
        id: from_db(row.try_get("id")?),
        created_at_ms: from_db(row.try_get("created_ms")?),
        expires_at_ms: from_db(row.try_get("expires_ms")?),
    })
}

/// Reads the state of the invite with token hash `$1` at `$2` milliseconds.
const INVITE_STATE: &str = "SELECT id, used_at IS NOT NULL AS used,
        cancelled_at IS NOT NULL AS cancelled,
        expires_at <= to_timestamp($2::double precision / 1000) AS expired
 FROM invites WHERE token_hash = $1";

/// The id of the invite in a row of [`INVITE_STATE`], if it works.
fn working_invite(row: Option<PgRow>) -> Result<i64> {
    let row = row.ok_or(InviteProblem::Unknown)?;
    let problem = InviteProblem::of(
        row.try_get("used")?,
        row.try_get("cancelled")?,
        row.try_get("expired")?,
    );
    match problem {
        Some(problem) => Err(problem.into()),
        None => Ok(row.try_get("id")?),
    }
}

fn role(is_owner: bool) -> Role {
    if is_owner { Role::Owner } else { Role::Member }
}

/// The households of the user `$1`, each as they see it.
const MEMBERSHIPS: &str = "SELECT h.id, h.name, m.is_owner
 FROM household_members m JOIN households h ON h.id = m.household_id
 WHERE m.user_id = $1";

fn household(row: &PgRow) -> core::result::Result<Household, laravel::db::sqlx::Error> {
    Ok(Household {
        id: from_db(row.try_get("id")?),
        name: row.try_get("name")?,
        role: role(row.try_get("is_owner")?),
        members: Vec::new(),
    })
}

/// Fills in the members of households read without them.
async fn load_members(connection: &mut Tx<'_>, households: &mut [Household]) -> Result<()> {
    let ids: Vec<i64> = households.iter().map(|h| to_db(h.id)).collect();
    let rows = connection
        .query(
            "SELECT m.household_id, u.id, u.public_name AS name, u.first_name, m.is_owner,
            p.version AS picture
         FROM household_members m JOIN users u ON u.id = m.user_id
         LEFT JOIN profile_pictures p ON p.user_id = u.id
         WHERE m.household_id = ANY($1) ORDER BY m.joined",
        )
        .bind(ids)
        .fetch_all()
        .await?;
    for row in &rows {
        let id = from_db(row.try_get("household_id")?);
        if let Some(found) = households.iter_mut().find(|h| h.id == id) {
            found.members.push(Member {
                id: UserId(from_db(row.try_get("id")?)),
                name: row.try_get("name")?,
                role: role(row.try_get("is_owner")?),
                first_name: row.try_get("first_name")?,
                picture: row.try_get::<Option<i64>, _>("picture")?.map(from_db),
            });
        }
    }
    Ok(())
}

/// A household as `user` sees it, if they are a member of it.
async fn membership(connection: &mut Tx<'_>, user: UserId, id: i64) -> Result<Household> {
    let query = format!("{MEMBERSHIPS} AND h.id = $2");
    let row = connection
        .query(AssertSqlSafe(query))
        .bind(to_db(user.0))
        .bind(id)
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchHousehold)?;
    Ok(household(&row)?)
}

/// The columns of a task, as `tasks t` provides them.
const TASK_COLUMNS: &str = "t.id, t.household_id, t.title, t.note, t.due, t.assignee_id, t.done, t.version, \
     t.repeat_kind, t.repeat_every, t.repeat_checked, t.repeat_previous, t.deleted";

/// Tasks that `$1` can see: their personal ones and those of their households.
const VISIBLE_TO: &str = "(t.household_id IS NULL AND t.owner_id = $1
     OR t.household_id IN (SELECT household_id FROM household_members WHERE user_id = $1))";

fn task(row: &PgRow) -> core::result::Result<Task, laravel::db::sqlx::Error> {
    let household: Option<i64> = row.try_get("household_id")?;
    let assignee: Option<i64> = row.try_get("assignee_id")?;
    Ok(Task {
        id: from_db(row.try_get("id")?),
        space: household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id))),
        title: row.try_get("title")?,
        note: row.try_get("note")?,
        due: row.try_get("due")?,
        assignee: assignee.map(|id| UserId(from_db(id))),
        done: row.try_get("done")?,
        repeat: repeat(row)?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn kind_name(kind: RepeatKind) -> &'static str {
    match kind {
        RepeatKind::Chore => "chore",
        RepeatKind::Maintenance => "maintenance",
        RepeatKind::Plant => "plant",
        RepeatKind::Pet => "pet",
    }
}

fn repeat(row: &PgRow) -> core::result::Result<Option<Repeat>, laravel::db::sqlx::Error> {
    let kind: Option<String> = row.try_get("repeat_kind")?;
    let every: Option<i32> = row.try_get("repeat_every")?;
    let (Some(kind), Some(every)) = (kind, every) else {
        return Ok(None);
    };
    let kind = match kind.as_str() {
        "chore" => RepeatKind::Chore,
        "maintenance" => RepeatKind::Maintenance,
        "plant" => RepeatKind::Plant,
        "pet" => RepeatKind::Pet,
        other => {
            return Err(laravel::db::sqlx::Error::Decode(
                format!("unknown task kind {other}").into(),
            ));
        }
    };
    Ok(Some(Repeat {
        kind,
        every_days: u16::try_from(every)
            .map_err(|e| laravel::db::sqlx::Error::Decode(Box::new(e)))?,
        checked: row.try_get("repeat_checked")?,
        previous: row.try_get("repeat_previous")?,
    }))
}

/// Locks and reads a task `user` can see, with the version to give it if it
/// changes. A deleted one is returned too; callers decide.
async fn visible_task(connection: &mut Tx<'_>, user: UserId, task_id: u64) -> Result<(Task, i64)> {
    let row = connection.query(AssertSqlSafe(format!(
        "SELECT {TASK_COLUMNS}, t.owner_id FROM tasks t WHERE t.id = $2 AND {VISIBLE_TO} FOR UPDATE OF t"
    )))
    .bind(to_db(user.0))
    .bind(to_db(task_id))
    .fetch_optional()
    .await?
    .ok_or(StoreError::NoSuchTask)?;
    Ok((task(&row)?, row.try_get("owner_id")?))
}

/// Everyone who can see something of `owner` in `space`.
async fn audience(connection: &mut Tx<'_>, space: TaskSpace, owner: i64) -> Result<Vec<UserId>> {
    let ids: Vec<i64> = match space {
        TaskSpace::Personal => vec![owner],
        TaskSpace::Household(id) => connection
            .query("SELECT user_id FROM household_members WHERE household_id = $1 ORDER BY joined")
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| row.try_get("user_id"))
            .collect::<core::result::Result<_, _>>()?,
    };
    Ok(ids.into_iter().map(|id| UserId(from_db(id))).collect())
}

/// Takes the next task version. Holds the head row until the transaction
/// ends, which orders task changes by commit.
async fn next_task_version(connection: &mut Tx<'_>) -> Result<i64> {
    let head: i64 = connection
        .query("UPDATE task_head SET head = head + 1 WHERE id = 1 RETURNING head")
        .fetch_one()
        .await?
        .try_get("head")?;
    Ok(head)
}

/// The columns of a contact, as `contacts t` provides them.
const CONTACT_COLUMNS: &str =
    "t.id, t.household_id, t.name, t.role, t.phone, t.email, t.note, t.deleted, t.version";

fn contact(row: &PgRow) -> core::result::Result<Contact, laravel::db::sqlx::Error> {
    let household: Option<i64> = row.try_get("household_id")?;
    Ok(Contact {
        id: from_db(row.try_get("id")?),
        space: household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id))),
        fields: ContactFields {
            name: row.try_get("name")?,
            role: row.try_get("role")?,
            phone: row.try_get("phone")?,
            email: row.try_get("email")?,
            note: row.try_get("note")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

/// Everyone who can see `contact`.
async fn contact_audience(
    connection: &mut Tx<'_>,
    contact: &Contact,
    owner: i64,
) -> Result<Vec<UserId>> {
    let ids: Vec<i64> = match contact.space {
        TaskSpace::Personal => vec![owner],
        TaskSpace::Household(id) => connection
            .query("SELECT user_id FROM household_members WHERE household_id = $1 ORDER BY joined")
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| row.try_get("user_id"))
            .collect::<core::result::Result<_, _>>()?,
    };
    Ok(ids.into_iter().map(|id| UserId(from_db(id))).collect())
}

/// Takes the next contact version, holding the head row until the transaction
/// ends; see [`next_task_version`].
async fn next_contact_version(connection: &mut Tx<'_>) -> Result<i64> {
    let head: i64 = connection
        .query("UPDATE contact_head SET head = head + 1 WHERE id = 1 RETURNING head")
        .fetch_one()
        .await?
        .try_get("head")?;
    Ok(head)
}

/// A contact `user` can see, with its owner.
async fn visible_contact(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<(Contact, i64)> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {CONTACT_COLUMNS}, t.owner_id FROM contacts t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchContact)?;
    Ok((contact(&row)?, row.try_get("owner_id")?))
}

/// The columns of a item, as `items t` provides them.
const ITEM_COLUMNS: &str =
    "t.id, t.household_id, t.name, t.place, t.quantity, t.note, t.deleted, t.version";

fn from_db_quantity(quantity: i32) -> u32 {
    u32::try_from(quantity).unwrap_or(0)
}

fn item(row: &PgRow) -> core::result::Result<Item, laravel::db::sqlx::Error> {
    let household: Option<i64> = row.try_get("household_id")?;
    Ok(Item {
        id: from_db(row.try_get("id")?),
        space: household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id))),
        fields: ItemFields {
            name: row.try_get("name")?,
            place: row.try_get("place")?,
            quantity: from_db_quantity(row.try_get("quantity")?),
            note: row.try_get("note")?,
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

/// Everyone who can see `item`.
async fn item_audience(connection: &mut Tx<'_>, item: &Item, owner: i64) -> Result<Vec<UserId>> {
    let ids: Vec<i64> = match item.space {
        TaskSpace::Personal => vec![owner],
        TaskSpace::Household(id) => connection
            .query("SELECT user_id FROM household_members WHERE household_id = $1 ORDER BY joined")
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| row.try_get("user_id"))
            .collect::<core::result::Result<_, _>>()?,
    };
    Ok(ids.into_iter().map(|id| UserId(from_db(id))).collect())
}

/// Takes the next item version, holding the head row until the transaction
/// ends; see [`next_task_version`].
async fn next_item_version(connection: &mut Tx<'_>) -> Result<i64> {
    let head: i64 = connection
        .query("UPDATE item_head SET head = head + 1 WHERE id = 1 RETURNING head")
        .fetch_one()
        .await?
        .try_get("head")?;
    Ok(head)
}

/// A item `user` can see, with its owner.
async fn visible_item(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<(Item, i64)> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {ITEM_COLUMNS}, t.owner_id FROM items t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchItem)?;
    Ok((item(&row)?, row.try_get("owner_id")?))
}

/// The columns of a note, as `notes t` provides them.
const NOTE_COLUMNS: &str = "t.id, t.household_id, t.title, t.body, t.created, t.deleted, t.version";

/// Notes that `$1` can see: their personal ones and those of their households.
const NOTE_VISIBLE_TO: &str = "(t.household_id IS NULL AND t.owner_id = $1
     OR t.household_id IN (SELECT household_id FROM household_members WHERE user_id = $1))";

fn note(row: &PgRow) -> core::result::Result<Note, laravel::db::sqlx::Error> {
    let household: Option<i64> = row.try_get("household_id")?;
    Ok(Note {
        id: from_db(row.try_get("id")?),
        space: household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id))),
        title: row.try_get("title")?,
        text: row.try_get("body")?,
        created: from_db(row.try_get("created")?),
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

/// Takes the next note version. Holds the head row until the transaction
/// ends, which orders note changes by commit.
async fn next_note_version(connection: &mut Tx<'_>) -> Result<i64> {
    let head: i64 = connection
        .query("UPDATE note_head SET head = head + 1 WHERE id = 1 RETURNING head")
        .fetch_one()
        .await?
        .try_get("head")?;
    Ok(head)
}

/// The columns of a calendar entry, as `calendar_entries e` provides them.
const ENTRY_COLUMNS: &str =
    "e.id, e.owner_id, e.household_id, e.title, e.color, e.day, e.deleted, e.version";

/// Entries that `$1` can see.
const ENTRY_VISIBLE_TO: &str = "(e.household_id IS NULL AND e.owner_id = $1
     OR e.household_id IN (SELECT household_id FROM household_members WHERE user_id = $1))";

fn entry(row: &PgRow) -> core::result::Result<CalendarEntry, laravel::db::sqlx::Error> {
    let household: Option<i64> = row.try_get("household_id")?;
    Ok(CalendarEntry {
        id: from_db(row.try_get("id")?),
        space: household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id))),
        owner: UserId(from_db(row.try_get("owner_id")?)),
        title: row.try_get("title")?,
        color: row.try_get("color")?,
        day: row.try_get("day")?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

async fn entry_audience(connection: &mut Tx<'_>, entry: &CalendarEntry) -> Result<Vec<UserId>> {
    let ids: Vec<i64> = match entry.space {
        TaskSpace::Personal => vec![to_db(entry.owner.0)],
        TaskSpace::Household(id) => connection
            .query("SELECT user_id FROM household_members WHERE household_id = $1 ORDER BY joined")
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| row.try_get("user_id"))
            .collect::<core::result::Result<_, _>>()?,
    };
    Ok(ids.into_iter().map(|id| UserId(from_db(id))).collect())
}

/// Takes the next calendar version, holding the head row until the
/// transaction ends, as for tasks.
async fn next_entry_version(connection: &mut Tx<'_>) -> Result<i64> {
    let head: i64 = connection
        .query("UPDATE calendar_head SET head = head + 1 WHERE id = 1 RETURNING head")
        .fetch_one()
        .await?
        .try_get("head")?;
    Ok(head)
}

/// A household with its members.
async fn complete(connection: &mut Tx<'_>, household: Household) -> Result<Household> {
    let mut one = [household];
    load_members(connection, &mut one).await?;
    let [household] = one;
    Ok(household)
}

/// Holds a household's row until the transaction ends. Every change to its
/// members or invites starts with this, so that they happen one at a time.
async fn lock_household(connection: &mut Tx<'_>, id: i64) -> Result<()> {
    connection
        .query("SELECT id FROM households WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchHousehold)?;
    Ok(())
}

/// Locks the household and requires `user` to be one of its owners.
async fn require_owner(connection: &mut Tx<'_>, user: UserId, id: i64) -> Result<()> {
    lock_household(connection, id).await?;
    match membership(connection, user, id).await?.role {
        Role::Owner => Ok(()),
        Role::Member => Err(StoreError::NotOwner),
    }
}

/// The state of the household invite with token hash `$1` at `$2`
/// milliseconds.
const HOUSEHOLD_INVITE_STATE: &str = "SELECT i.id, i.used_by,
        i.used_at IS NOT NULL AS used, i.cancelled_at IS NOT NULL AS cancelled,
        i.expires_at <= to_timestamp($2::double precision / 1000) AS expired,
        h.name AS household, u.public_name AS invited_by
 FROM household_invites i
 JOIN households h ON h.id = i.household_id
 JOIN users u ON u.id = i.created_by
 WHERE i.token_hash = $1";

fn invite_problem(
    row: &PgRow,
) -> core::result::Result<Option<InviteProblem>, laravel::db::sqlx::Error> {
    Ok(InviteProblem::of(
        row.try_get("used")?,
        row.try_get("cancelled")?,
        row.try_get("expired")?,
    ))
}

const PROFILE: &str = "SELECT u.handle, u.first_name, u.middle_name, u.surname,
        u.birthday::text AS birthday, u.language, u.format_locale, u.currency,
        u.first_weekday, u.unit_system, p.version AS picture
 FROM users u LEFT JOIN profile_pictures p ON p.user_id = u.id
 WHERE u.id = $1";

fn profile(row: &PgRow) -> core::result::Result<Profile, laravel::db::sqlx::Error> {
    Ok(Profile {
        handle: row.try_get("handle")?,
        first_name: row.try_get("first_name")?,
        middle_name: row.try_get("middle_name")?,
        surname: row.try_get("surname")?,
        birthday: row.try_get("birthday")?,
        language: row.try_get("language")?,
        format_locale: row.try_get("format_locale")?,
        currency: row.try_get("currency")?,
        first_weekday: row.try_get("first_weekday")?,
        unit_system: row.try_get("unit_system")?,
        picture: row.try_get::<Option<i64>, _>("picture")?.map(from_db),
    })
}

fn all(rows: &[PgRow]) -> Result<Vec<Sequenced>> {
    Ok(rows
        .iter()
        .map(sequenced)
        .collect::<core::result::Result<_, _>>()?)
}

impl Repository {
    /// Reads a task the caller can see, lets `change` alter it, and stores it
    /// with the next version if it differs.
    async fn rewrite_task(
        &self,
        user: UserId,
        task_id: u64,
        change: impl FnOnce(&mut Task) -> Result<()>,
    ) -> Result<TaskChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_task_version(&mut tx).await?;
        let (before, owner) = visible_task(&mut tx, user, task_id).await?;
        let mut found = before.clone();
        change(&mut found)?;
        let changed = found != before;
        if changed {
            let repeat = found.repeat.as_ref();
            tx.query(
                "UPDATE tasks SET title = $2, note = $3, repeat_kind = $4, repeat_every = $5,
                    repeat_checked = $6, repeat_previous = $7, deleted = $8, version = $9
                 WHERE id = $1",
            )
            .bind(to_db(task_id))
            .bind(&found.title)
            .bind(&found.note)
            .bind(repeat.map(|r| kind_name(r.kind)))
            .bind(repeat.map(|r| i32::from(r.every_days)))
            .bind(repeat.and_then(|r| r.checked.as_deref()))
            .bind(repeat.and_then(|r| r.previous.as_deref()))
            .bind(found.deleted)
            .bind(version)
            .execute()
            .await?;
            found.version = from_db(version);
        }
        let audience = audience(&mut tx, found.space, owner).await?;
        // Without a change the transaction is dropped, which gives the version
        // back.
        if changed {
            tx.commit().await?;
        }
        Ok(TaskChange {
            task: found,
            audience,
            changed,
        })
    }

    async fn channel_exists(&self, channel: ChannelId) -> Result<bool> {
        Ok(conn()?
            .query("SELECT 1 FROM channels WHERE id = $1")
            .bind(to_db(channel.0))
            .fetch_optional()
            .await?
            .is_some())
    }
}

impl Repository {
    pub async fn register(
        &self,
        email: &str,
        password_hash: &str,
        invite_hash: Option<&str>,
        now_ms: u64,
    ) -> Result<Account> {
        let mut tx = conn()?.begin().await?;
        // Serialises registrations, so the count below cannot go stale and two
        // first registrations cannot both become admin.
        tx.query("SELECT pg_advisory_xact_lock(7001)")
            .execute()
            .await?;
        let first = tx
            .query("SELECT NOT EXISTS (SELECT 1 FROM users WHERE email IS NOT NULL) AS first")
            .fetch_one()
            .await?
            .try_get::<bool, _>("first")?;
        // The row lock holds off a cancellation until the account is stored.
        let invite = match invite_hash {
            Some(hash) => {
                // The statement is made of constants only.
                let query = format!("{INVITE_STATE} FOR UPDATE");
                let row = tx
                    .query(AssertSqlSafe(query))
                    .bind(hash)
                    .bind(now_ms as f64)
                    .fetch_optional()
                    .await?;
                Some(working_invite(row)?)
            }
            None => None,
        };
        if invite.is_none() && !first {
            let mode = tx
                .query("SELECT value FROM server_settings WHERE key = 'registration'")
                .fetch_optional()
                .await?;
            let open = match mode {
                Some(row) => row.try_get::<String, _>("value")? == "open",
                None => false,
            };
            if !open {
                return Err(StoreError::RegistrationClosed);
            }
        }
        let inserted = tx
            .query(
                "INSERT INTO users (name, email, password_hash, is_admin)
             VALUES ('', $1, $2, $3) RETURNING id",
            )
            .bind(email)
            .bind(password_hash)
            .bind(first)
            .fetch_one()
            .await;
        let row = match inserted {
            Ok(row) => row,
            Err(e) if db::is_unique_violation(&e) => {
                return Err(StoreError::EmailTaken);
            }
            Err(e) => return Err(e.into()),
        };
        if let Some(id) = invite {
            tx.query(
                "UPDATE invites SET used_at = to_timestamp($2::double precision / 1000)
                 WHERE id = $1",
            )
            .bind(id)
            .bind(now_ms as f64)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(Account {
            user: User {
                id: UserId(from_db(row.try_get("id")?)),
                name: String::new(),
            },
            is_admin: first,
        })
    }

    /// Records an invite that works until `expires_at_ms`.
    pub async fn create_invite(
        &self,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite> {
        // The statement is made of constants only.
        let query = format!(
            "INSERT INTO invites (token_hash, created_at, expires_at)
             VALUES ($1, to_timestamp($2::double precision / 1000),
                     to_timestamp($3::double precision / 1000))
             RETURNING {INVITE}"
        );
        let row = conn()?
            .query(AssertSqlSafe(query))
            .bind(token_hash)
            .bind(created_at_ms as f64)
            .bind(expires_at_ms as f64)
            .fetch_one()
            .await?;
        Ok(invite(&row)?)
    }

    /// The invites that work at `now_ms`, newest first.
    pub async fn open_invites(&self, now_ms: u64) -> Result<Vec<Invite>> {
        // The statement is made of constants only.
        let query = format!(
            "SELECT {INVITE} FROM invites
             WHERE used_at IS NULL AND cancelled_at IS NULL
               AND expires_at > to_timestamp($1::double precision / 1000)
             ORDER BY id DESC"
        );
        let rows = conn()?
            .query(AssertSqlSafe(query))
            .bind(now_ms as f64)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(invite)
            .collect::<core::result::Result<_, _>>()?)
    }

    /// Fails with [`StoreError::Invite`] if the invite does not work.
    pub async fn check_invite(&self, token_hash: &str, now_ms: u64) -> Result<()> {
        let row = conn()?
            .query(INVITE_STATE)
            .bind(token_hash)
            .bind(now_ms as f64)
            .fetch_optional()
            .await?;
        working_invite(row)?;
        Ok(())
    }

    /// Stops an invite from working. Cancelling it again is not an error; one
    /// that was used gives [`InviteProblem::Used`], an unknown one
    /// [`StoreError::NoSuchInvite`].
    pub async fn cancel_invite(&self, id: u64, now_ms: u64) -> Result<()> {
        // Waits for a registration that holds the row, and then sees it used.
        let cancelled = conn()?
            .query(
                "UPDATE invites SET cancelled_at =
                 coalesce(cancelled_at, to_timestamp($2::double precision / 1000))
             WHERE id = $1 AND used_at IS NULL",
            )
            .bind(to_db(id))
            .bind(now_ms as f64)
            .execute()
            .await?;
        if cancelled.rows_affected() > 0 {
            return Ok(());
        }
        let exists = conn()?
            .query("SELECT 1 FROM invites WHERE id = $1")
            .bind(to_db(id))
            .fetch_optional()
            .await?
            .is_some();
        Err(if exists {
            InviteProblem::Used.into()
        } else {
            StoreError::NoSuchInvite
        })
    }

    /// The account and password hash for a lower-case email.
    pub async fn credentials(&self, email: &str) -> Result<Option<(Account, String)>> {
        let row = conn()?
            .query(
                "SELECT id, public_name AS name, is_admin, password_hash FROM users
             WHERE email = $1 AND password_hash IS NOT NULL AND banned_at IS NULL",
            )
            .bind(email)
            .fetch_optional()
            .await?;
        row.map(|row| Ok((account(&row)?, row.try_get("password_hash")?)))
            .transpose()
    }

    pub async fn password_hash(&self, user: UserId) -> Result<Option<String>> {
        let row = conn()?
            .query("SELECT password_hash FROM users WHERE id = $1")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        Ok(row.and_then(|row| row.try_get("password_hash").ok()))
    }

    /// Stores the new hash and ends every session of the user except
    /// `keep_token_hash`.
    pub async fn change_password(
        &self,
        user: UserId,
        password_hash: &str,
        keep_token_hash: &str,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query("UPDATE users SET password_hash = $2 WHERE id = $1")
            .bind(to_db(user.0))
            .bind(password_hash)
            .execute()
            .await?;
        tx.query("DELETE FROM sessions WHERE user_id = $1 AND token_hash <> $2")
            .bind(to_db(user.0))
            .bind(keep_token_hash)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Records a session until `expires_at_ms` (Unix time) and forgets expired
    /// ones.
    pub async fn create_session(
        &self,
        user: UserId,
        token_hash: &str,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "DELETE FROM sessions WHERE expires_at <= to_timestamp($1::double precision / 1000)",
        )
        .bind(now_ms as f64)
        .execute()
        .await?;
        tx.query(
            "INSERT INTO sessions (token_hash, user_id, expires_at)
             VALUES ($1, $2, to_timestamp($3::double precision / 1000))",
        )
        .bind(token_hash)
        .bind(to_db(user.0))
        .bind(expires_at_ms as f64)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The account of a session that has not expired at `now_ms`.
    pub async fn account_for_token(
        &self,
        token_hash: &str,
        now_ms: u64,
    ) -> Result<Option<Account>> {
        let row = conn()?.query(
            "SELECT u.id, u.public_name AS name, u.is_admin FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.expires_at > to_timestamp($2::double precision / 1000)
               AND u.banned_at IS NULL",
        )
        .bind(token_hash)
        .bind(now_ms as f64)
        .fetch_optional()
        .await?;
        row.map(|row| account(&row)).transpose().map_err(Into::into)
    }

    pub async fn end_session(&self, token_hash: &str) -> Result<()> {
        conn()?
            .query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn registration_mode(&self) -> Result<RegistrationMode> {
        let row = conn()?
            .query("SELECT value FROM server_settings WHERE key = 'registration'")
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) if row.try_get::<String, _>("value")? == "open" => RegistrationMode::Open,
            _ => RegistrationMode::Invite,
        })
    }

    pub async fn set_registration_mode(&self, mode: RegistrationMode) -> Result<()> {
        let value = match mode {
            RegistrationMode::Open => "open",
            RegistrationMode::Invite => "invite",
        };
        conn()?
            .query(
                "INSERT INTO server_settings (key, value) VALUES ('registration', $1)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            )
            .bind(value)
            .execute()
            .await?;
        Ok(())
    }

    /// An ordinary server setting, by key.
    pub async fn server_setting(&self, key: &str) -> Result<Option<String>> {
        let row = conn()?
            .query("SELECT value FROM server_settings WHERE key = $1")
            .bind(key)
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => Some(row.try_get("value")?),
            None => None,
        })
    }

    pub async fn set_server_setting(&self, key: &str, value: &str) -> Result<()> {
        conn()?
            .query(
                "INSERT INTO server_settings (key, value) VALUES ($1, $2)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            )
            .bind(key)
            .bind(value)
            .execute()
            .await?;
        Ok(())
    }

    /// The encrypted value of a secret setting, if one is stored.
    pub async fn secret_ciphertext(&self, name: &str) -> Result<Option<String>> {
        let row = conn()?
            .query("SELECT ciphertext FROM server_secrets WHERE name = $1")
            .bind(name)
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => Some(row.try_get("ciphertext")?),
            None => None,
        })
    }

    pub async fn set_secret_ciphertext(&self, name: &str, ciphertext: &str) -> Result<()> {
        conn()?
            .query(
                "INSERT INTO server_secrets (name, ciphertext) VALUES ($1, $2)
             ON CONFLICT (name) DO UPDATE SET ciphertext = EXCLUDED.ciphertext, updated_at = now()",
            )
            .bind(name)
            .bind(ciphertext)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn clear_secret(&self, name: &str) -> Result<()> {
        conn()?
            .query("DELETE FROM server_secrets WHERE name = $1")
            .bind(name)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn profile(&self, user: UserId) -> Result<Profile> {
        let row = conn()?
            .query(PROFILE)
            .bind(to_db(user.0))
            .fetch_one()
            .await?;
        Ok(profile(&row)?)
    }

    /// Applies an already checked change: absent fields stay, empty strings
    /// remove. A handle that someone else has gives
    /// [`StoreError::HandleTaken`] and changes nothing, however many claims run
    /// at once.
    pub async fn update_profile(&self, user: UserId, change: &ProfileUpdate) -> Result<Profile> {
        // For each column, a NULL parameter keeps the value and an empty one
        // removes it. The unique index decides between claims of one handle.
        let updated = conn()?
            .query(
                "UPDATE users SET
                handle        = nullif(coalesce($2, handle), ''),
                first_name    = nullif(coalesce($3, first_name), ''),
                middle_name   = nullif(coalesce($4, middle_name), ''),
                surname       = nullif(coalesce($5, surname), ''),
                birthday      = nullif(coalesce($6, birthday::text), '')::date,
                language      = nullif(coalesce($7, language), ''),
                format_locale = nullif(coalesce($8, format_locale), ''),
                currency      = nullif(coalesce($9, currency), ''),
                first_weekday = nullif(coalesce($10, first_weekday), ''),
                unit_system   = nullif(coalesce($11, unit_system), '')
             WHERE id = $1",
            )
            .bind(to_db(user.0))
            .bind(&change.handle)
            .bind(&change.first_name)
            .bind(&change.middle_name)
            .bind(&change.surname)
            .bind(&change.birthday)
            .bind(&change.language)
            .bind(&change.format_locale)
            .bind(&change.currency)
            .bind(&change.first_weekday)
            .bind(&change.unit_system)
            .execute()
            .await;
        match updated {
            Ok(_) => self.profile(user).await,
            Err(e) if db::is_unique_violation(&e) => Err(StoreError::HandleTaken),
            Err(e) => Err(e.into()),
        }
    }

    /// The profile picture file.
    pub async fn picture(&self, user: UserId) -> Result<Option<Vec<u8>>> {
        let row = conn()?
            .query("SELECT data FROM profile_pictures WHERE user_id = $1")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        Ok(row.map(|row| row.try_get("data")).transpose()?)
    }

    /// The picture of `owner`, if `user` is `owner` or shares a household with
    /// them. Without a picture, or without sharing, there is none to see.
    pub async fn picture_seen_by(&self, user: UserId, owner: UserId) -> Result<Option<Vec<u8>>> {
        let row = conn()?
            .query(
                "SELECT p.data FROM profile_pictures p
                 WHERE p.user_id = $2
                   AND ($1 = $2 OR EXISTS (
                     SELECT 1 FROM household_members a JOIN household_members b
                       ON a.household_id = b.household_id
                     WHERE a.user_id = $1 AND b.user_id = $2))",
            )
            .bind(to_db(user.0))
            .bind(to_db(owner.0))
            .fetch_optional()
            .await?;
        Ok(row.map(|row| row.try_get("data")).transpose()?)
    }

    /// Replaces the picture, or removes it with `None`.
    pub async fn set_picture(&self, user: UserId, picture: Option<&[u8]>) -> Result<Profile> {
        match picture {
            Some(data) => {
                conn()?
                    .query(
                        "INSERT INTO profile_pictures (user_id, data, version)
                     VALUES ($1, $2, nextval('profile_picture_version'))
                     ON CONFLICT (user_id)
                     DO UPDATE SET data = EXCLUDED.data, version = EXCLUDED.version",
                    )
                    .bind(to_db(user.0))
                    .bind(data)
                    .execute()
                    .await?;
            }
            None => {
                conn()?
                    .query("DELETE FROM profile_pictures WHERE user_id = $1")
                    .bind(to_db(user.0))
                    .execute()
                    .await?;
            }
        }
        self.profile(user).await
    }

    /// Creates a household with `owner` as its first member and owner.
    pub async fn create_household(
        &self,
        owner: UserId,
        name: &str,
        created_at_ms: u64,
    ) -> Result<Household> {
        let mut tx = conn()?.begin().await?;
        let id: i64 = tx
            .query(
                "INSERT INTO households (name, created_at)
             VALUES ($1, to_timestamp($2::double precision / 1000)) RETURNING id",
            )
            .bind(name)
            .bind(to_db(created_at_ms))
            .fetch_one()
            .await?
            .try_get("id")?;
        tx.query(
            "INSERT INTO household_members (household_id, user_id, is_owner)
             VALUES ($1, $2, true)",
        )
        .bind(id)
        .bind(to_db(owner.0))
        .execute()
        .await?;
        let created = Household {
            id: from_db(id),
            name: name.to_owned(),
            role: Role::Owner,
            members: Vec::new(),
        };
        let created = complete(&mut tx, created).await?;
        tx.commit().await?;
        Ok(created)
    }

    /// The households `user` is a member of, in the order they joined them.
    pub async fn households(&self, user: UserId) -> Result<Vec<Household>> {
        let query = format!("{MEMBERSHIPS} ORDER BY m.joined");
        let mut connection = conn()?.begin().await?;
        let rows = connection
            .query(AssertSqlSafe(query))
            .bind(to_db(user.0))
            .fetch_all()
            .await?;
        let mut households = rows
            .iter()
            .map(household)
            .collect::<core::result::Result<Vec<_>, _>>()?;
        load_members(&mut connection, &mut households).await?;
        Ok(households)
    }

    /// A household as `user` sees it, with the invites that work at `now_ms`
    /// if they are an owner. [`StoreError::NoSuchHousehold`] unless they are
    /// a member, as for every method below that takes a user and a household.
    pub async fn household(
        &self,
        user: UserId,
        household: u64,
        now_ms: u64,
    ) -> Result<HouseholdDetails> {
        let mut tx = conn()?.begin().await?;
        let id = to_db(household);
        // Holds the caller's membership while the reads below run, so that the
        // members and invites fit the role they are shown with. (A snapshot
        // would do too, but a transaction cannot choose one inside the outer
        // transaction that tests run in.)
        tx.query(
            "SELECT 1 FROM household_members WHERE household_id = $1 AND user_id = $2 FOR SHARE",
        )
        .bind(id)
        .bind(to_db(user.0))
        .fetch_optional()
        .await?;
        let mut seen = membership(&mut tx, user, id).await?;
        let rows = tx
            .query(
                "SELECT u.id, u.public_name AS name, u.first_name, m.is_owner,
                p.version AS picture
             FROM household_members m JOIN users u ON u.id = m.user_id
             LEFT JOIN profile_pictures p ON p.user_id = u.id
             WHERE m.household_id = $1 ORDER BY m.joined",
            )
            .bind(id)
            .fetch_all()
            .await?;
        let members = rows
            .iter()
            .map(|row| {
                Ok(Member {
                    id: UserId(from_db(row.try_get("id")?)),
                    name: row.try_get("name")?,
                    role: role(row.try_get("is_owner")?),
                    first_name: row.try_get("first_name")?,
                    picture: row.try_get::<Option<i64>, _>("picture")?.map(from_db),
                })
            })
            .collect::<core::result::Result<_, laravel::db::sqlx::Error>>()?;
        let mut invites = Vec::new();
        if seen.role == Role::Owner {
            let query = format!(
                "SELECT {INVITE} FROM household_invites
                 WHERE household_id = $1 AND used_at IS NULL AND cancelled_at IS NULL
                   AND expires_at > to_timestamp($2::double precision / 1000)
                 ORDER BY id DESC"
            );
            let rows = tx
                .query(AssertSqlSafe(query))
                .bind(id)
                .bind(to_db(now_ms))
                .fetch_all()
                .await?;
            invites = rows
                .iter()
                .map(invite)
                .collect::<core::result::Result<_, _>>()?;
        }
        seen.members.clone_from(&members);
        tx.commit().await?;
        Ok(HouseholdDetails {
            household: seen,
            members,
            invites,
        })
    }

    /// Removes `member`, who may be `actor` themselves; anyone else only an
    /// owner may remove. In one atomic step, so that however many requests run
    /// at once, a household with members always keeps an owner: the only owner
    /// cannot leave while others remain ([`StoreError::OwnerMustStay`]). A
    /// household that loses its last member is deleted with its invites.
    pub async fn remove_member(&self, actor: UserId, household: u64, member: UserId) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let id = to_db(household);
        lock_household(&mut tx, id).await?;
        let acting = membership(&mut tx, actor, id).await?;
        if member != actor && acting.role != Role::Owner {
            return Err(StoreError::NotOwner);
        }
        let removed = tx
            .query("DELETE FROM household_members WHERE household_id = $1 AND user_id = $2")
            .bind(id)
            .bind(to_db(member.0))
            .execute()
            .await?;
        if removed.rows_affected() == 0 {
            return Err(StoreError::NoSuchMember);
        }
        let row = tx
            .query(
                "SELECT count(*) AS members, count(*) FILTER (WHERE is_owner) AS owners
             FROM household_members WHERE household_id = $1",
            )
            .bind(id)
            .fetch_one()
            .await?;
        if row.try_get::<i64, _>("members")? == 0 {
            tx.query("DELETE FROM households WHERE id = $1")
                .bind(id)
                .execute()
                .await?;
        } else if row.try_get::<i64, _>("owners")? == 0 {
            // Dropping the transaction takes the removal back.
            return Err(StoreError::OwnerMustStay);
        }
        tx.commit().await?;
        Ok(())
    }

    /// Records an invite into a household. Owners only
    /// ([`StoreError::NotOwner`]).
    pub async fn create_household_invite(
        &self,
        actor: UserId,
        household: u64,
        token_hash: &str,
        created_at_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Invite> {
        let mut tx = conn()?.begin().await?;
        let id = to_db(household);
        require_owner(&mut tx, actor, id).await?;
        let query = format!(
            "INSERT INTO household_invites
                 (household_id, token_hash, created_by, created_at, expires_at)
             VALUES ($1, $2, $3, to_timestamp($4::double precision / 1000),
                     to_timestamp($5::double precision / 1000))
             RETURNING {INVITE}"
        );
        let row = tx
            .query(AssertSqlSafe(query))
            .bind(id)
            .bind(token_hash)
            .bind(to_db(actor.0))
            .bind(to_db(created_at_ms))
            .bind(to_db(expires_at_ms))
            .fetch_one()
            .await?;
        let created = invite(&row)?;
        tx.commit().await?;
        Ok(created)
    }

    /// Like [`cancel_invite`](Self::cancel_invite), for an invite into this
    /// household. Owners only.
    pub async fn cancel_household_invite(
        &self,
        actor: UserId,
        household: u64,
        invite: u64,
        now_ms: u64,
    ) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let id = to_db(household);
        require_owner(&mut tx, actor, id).await?;
        let row = tx
            .query(
                "SELECT used_at IS NOT NULL AS used FROM household_invites
             WHERE id = $1 AND household_id = $2",
            )
            .bind(to_db(invite))
            .bind(id)
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchInvite)?;
        if row.try_get("used")? {
            return Err(InviteProblem::Used.into());
        }
        tx.query(
            "UPDATE household_invites
             SET cancelled_at = COALESCE(cancelled_at,
                                         to_timestamp($2::double precision / 1000))
             WHERE id = $1",
        )
        .bind(to_db(invite))
        .bind(to_db(now_ms))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// What the invite offers; [`StoreError::Invite`] if it does not work.
    pub async fn household_offer(&self, token_hash: &str, now_ms: u64) -> Result<Offer> {
        let row = conn()?
            .query(HOUSEHOLD_INVITE_STATE)
            .bind(token_hash)
            .bind(to_db(now_ms))
            .fetch_optional()
            .await?
            .ok_or(InviteProblem::Unknown)?;
        if let Some(problem) = invite_problem(&row)? {
            return Err(problem.into());
        }
        Ok(Offer {
            household: row.try_get("household")?,
            invited_by: row.try_get("invited_by")?,
        })
    }

    /// Makes `user` a member through an invite, which is used up. One invite
    /// admits one person however many accept at once. A member keeps their
    /// membership and leaves the invite unused, and accepting an invite one
    /// has used, while still a member, succeeds again.
    pub async fn accept_household_invite(
        &self,
        user: UserId,
        token_hash: &str,
        now_ms: u64,
    ) -> Result<Household> {
        let mut tx = conn()?.begin().await?;
        // The household first, as everywhere, so that nothing can deadlock.
        let household: i64 = tx
            .query("SELECT household_id FROM household_invites WHERE token_hash = $1")
            .bind(token_hash)
            .fetch_optional()
            .await?
            .ok_or(InviteProblem::Unknown)?
            .try_get("household_id")?;
        match lock_household(&mut tx, household).await {
            // Deleted just now, and the invite with it.
            Err(StoreError::NoSuchHousehold) => return Err(InviteProblem::Unknown.into()),
            other => other?,
        }
        // Read after the lock, so that it shows what others have just done.
        let row = tx
            .query(HOUSEHOLD_INVITE_STATE)
            .bind(token_hash)
            .bind(to_db(now_ms))
            .fetch_optional()
            .await?
            .ok_or(InviteProblem::Unknown)?;
        let member = match membership(&mut tx, user, household).await {
            Ok(seen) => Some(seen),
            Err(StoreError::NoSuchHousehold) => None,
            Err(e) => return Err(e),
        };
        let used_by: Option<i64> = row.try_get("used_by")?;
        if let Some(seen) = &member
            && used_by == Some(to_db(user.0))
        {
            return complete(&mut tx, seen.clone()).await;
        }
        if let Some(problem) = invite_problem(&row)? {
            return Err(problem.into());
        }
        if let Some(seen) = member {
            return complete(&mut tx, seen).await;
        }
        tx.query(
            "INSERT INTO household_members (household_id, user_id, is_owner)
             VALUES ($1, $2, false)",
        )
        .bind(household)
        .bind(to_db(user.0))
        .execute()
        .await?;
        tx.query(
            "UPDATE household_invites
             SET used_by = $2, used_at = to_timestamp($3::double precision / 1000)
             WHERE id = $1",
        )
        .bind(row.try_get::<i64, _>("id")?)
        .bind(to_db(user.0))
        .bind(to_db(now_ms))
        .execute()
        .await?;
        let seen = membership(&mut tx, user, household).await?;
        let seen = complete(&mut tx, seen).await?;
        tx.commit().await?;
        Ok(seen)
    }

    pub async fn channels(&self) -> Result<Vec<Channel>> {
        let rows = conn()?
            .query("SELECT id, name FROM channels ORDER BY id")
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| {
                Ok(Channel {
                    id: ChannelId(from_db(row.try_get("id")?)),
                    name: row.try_get("name")?,
                })
            })
            .collect()
    }

    /// Creates the task, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the task it made
    /// first, as it is now. A household task needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]) and an assignee to be a member too
    /// ([`StoreError::InvalidAssignee`]); a personal one has no assignee.
    pub async fn create_task(&self, user: UserId, new: &CreateTask) -> Result<TaskChange> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // Locks the head first, so that creates with one key run one at a time
        // and versions follow commit order.
        let version = next_task_version(&mut tx).await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {TASK_COLUMNS}, t.owner_id FROM task_keys k
             JOIN tasks t ON t.id = k.task_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            let found = task(&row)?;
            let owner: i64 = row.try_get("owner_id")?;
            let audience = audience(&mut tx, found.space, owner).await?;
            // Nothing changed, so the version taken is given back.
            return Ok(TaskChange {
                task: found,
                audience,
                changed: false,
            });
        }
        let household = match new.space {
            TaskSpace::Personal => {
                if new.assignee.is_some() {
                    return Err(StoreError::InvalidAssignee);
                }
                None
            }
            TaskSpace::Household(id) => {
                membership(&mut tx, user, to_db(id)).await?;
                if let Some(assignee) = new.assignee {
                    let member = tx.query(
                        "SELECT 1 FROM household_members WHERE household_id = $1 AND user_id = $2",
                    )
                    .bind(to_db(id))
                    .bind(to_db(assignee.0))
                    .fetch_optional()
                    .await?;
                    if member.is_none() {
                        return Err(StoreError::InvalidAssignee);
                    }
                }
                Some(to_db(id))
            }
        };
        let row = tx.query(AssertSqlSafe(format!(
            "INSERT INTO tasks AS t (owner_id, household_id, title, note, due, assignee_id, done, version,
                                     repeat_kind, repeat_every)
             VALUES ($1, $2, $3, $4, $5, $6, false, $7, $8, $9) RETURNING {TASK_COLUMNS}"
        )))
        .bind(me)
        .bind(household)
        .bind(&new.title)
        .bind(&new.note)
        .bind(&new.due)
        .bind(new.assignee.map(|a| to_db(a.0)))
        .bind(version)
        .bind(new.repeat.map(|r| kind_name(r.kind)))
        .bind(new.repeat.map(|r| i32::from(r.every_days)))
        .fetch_one()
        .await?;
        let created = task(&row)?;
        tx.query("INSERT INTO task_keys (user_id, key, task_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        let audience = audience(&mut tx, created.space, me).await?;
        tx.commit().await?;
        Ok(TaskChange {
            task: created,
            audience,
            changed: true,
        })
    }

    /// Sets whether a task is done. Whoever can see the task may. The last
    /// change to arrive wins: it takes the next version. Setting the state a
    /// task is already in changes nothing. [`StoreError::NoSuchTask`] for a
    /// task `user` cannot see.
    pub async fn set_task_done(
        &self,
        user: UserId,
        task_id: u64,
        done: bool,
    ) -> Result<TaskChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_task_version(&mut tx).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {TASK_COLUMNS}, t.owner_id FROM tasks t WHERE t.id = $2 AND {VISIBLE_TO}"
            )))
            .bind(to_db(user.0))
            .bind(to_db(task_id))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchTask)?;
        let mut found = task(&row)?;
        let owner: i64 = row.try_get("owner_id")?;
        let changed = found.done != done;
        if changed {
            tx.query("UPDATE tasks SET done = $2, version = $3 WHERE id = $1")
                .bind(to_db(task_id))
                .bind(done)
                .bind(version)
                .execute()
                .await?;
            found.done = done;
            found.version = from_db(version);
        }
        let audience = audience(&mut tx, found.space, owner).await?;
        // Without a change the transaction is dropped, which gives the version
        // back.
        if changed {
            tx.commit().await?;
        }
        Ok(TaskChange {
            task: found,
            audience,
            changed,
        })
    }

    /// Changes the text of a task, and the kind and interval of a recurring
    /// one. [`StoreError::NotRecurring`] when `update` has a repeat and the
    /// task does not recur.
    pub async fn update_task(
        &self,
        user: UserId,
        task_id: u64,
        update: &UpdateTask,
    ) -> Result<TaskChange> {
        self.rewrite_task(user, task_id, |found| {
            if found.deleted {
                return Err(StoreError::NoSuchTask);
            }
            if update.repeat.is_some() && found.repeat.is_none() {
                return Err(StoreError::NotRecurring);
            }
            found.title = update.title.clone();
            found.note = update.note.clone();
            if let (Some(new), Some(repeat)) = (update.repeat, found.repeat.as_mut()) {
                repeat.kind = new.kind;
                repeat.every_days = new.every_days;
            }
            Ok(())
        })
        .await
    }

    /// Checks a recurring task on `day`, or with `None` takes the last check
    /// back. Checking the day it is already checked on changes nothing.
    pub async fn check_task(
        &self,
        user: UserId,
        task_id: u64,
        day: Option<&str>,
    ) -> Result<TaskChange> {
        self.rewrite_task(user, task_id, |found| {
            if found.deleted {
                return Err(StoreError::NoSuchTask);
            }
            let repeat = found.repeat.as_mut().ok_or(StoreError::NotRecurring)?;
            match day {
                Some(day) if repeat.checked.as_deref() != Some(day) => {
                    repeat.previous = repeat.checked.take();
                    repeat.checked = Some(day.to_owned());
                }
                Some(_) => {}
                None => repeat.checked = repeat.previous.take(),
            }
            Ok(())
        })
        .await
    }

    /// Deletes a task. The task stays as a record with `deleted` set, so that
    /// every device learns of it. Deleting a deleted task changes nothing.
    pub async fn delete_task(&self, user: UserId, task_id: u64) -> Result<TaskChange> {
        self.rewrite_task(user, task_id, |found| {
            found.deleted = true;
            Ok(())
        })
        .await
    }

    /// The tasks `user` can see with a version above `since`, lowest version
    /// first, and the highest version assigned.
    pub async fn tasks_since(&self, user: UserId, since: u64) -> Result<TasksResponse> {
        let mut tx = conn()?.begin().await?;
        // The head first, and only versions up to it: a change that commits
        // between the two reads is then neither missed nor skipped past.
        let head: i64 = tx
            .query("SELECT head FROM task_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {TASK_COLUMNS} FROM tasks t
             WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let tasks = rows
            .iter()
            .map(task)
            .collect::<core::result::Result<_, _>>()?;
        Ok(TasksResponse {
            tasks,
            head: from_db(head),
        })
    }

    /// Creates the contact, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the contact it made
    /// first, as it is now. A household contact needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    pub async fn create_contact(&self, user: UserId, new: &CreateContact) -> Result<ContactChange> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // Locks the head first, as for tasks.
        let version = next_contact_version(&mut tx).await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {CONTACT_COLUMNS}, t.owner_id FROM contact_keys k
             JOIN contacts t ON t.id = k.contact_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            let found = contact(&row)?;
            let owner: i64 = row.try_get("owner_id")?;
            let audience = contact_audience(&mut tx, &found, owner).await?;
            return Ok(ContactChange {
                contact: found,
                audience,
                changed: false,
            });
        }
        let household = match new.space {
            TaskSpace::Personal => None,
            TaskSpace::Household(id) => {
                membership(&mut tx, user, to_db(id)).await?;
                Some(to_db(id))
            }
        };
        let f = &new.fields;
        let row = tx.query(AssertSqlSafe(format!(
            "INSERT INTO contacts AS t (owner_id, household_id, name, role, phone, email, note, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING {CONTACT_COLUMNS}"
        )))
        .bind(me)
        .bind(household)
        .bind(&f.name)
        .bind(&f.role)
        .bind(&f.phone)
        .bind(&f.email)
        .bind(&f.note)
        .bind(version)
        .fetch_one()
        .await?;
        let created = contact(&row)?;
        tx.query("INSERT INTO contact_keys (user_id, key, contact_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        let audience = contact_audience(&mut tx, &created, me).await?;
        tx.commit().await?;
        Ok(ContactChange {
            contact: created,
            audience,
            changed: true,
        })
    }

    /// Replaces the fields of a contact. Whoever can see it may; the last
    /// change to arrive wins. Writing what is already there changes nothing.
    /// [`StoreError::NoSuchContact`] for one `user` cannot see or that was
    /// deleted.
    pub async fn update_contact(
        &self,
        user: UserId,
        id: u64,
        fields: &ContactFields,
    ) -> Result<ContactChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_contact_version(&mut tx).await?;
        let (mut found, owner) = visible_contact(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchContact);
        }
        let changed = found.fields != *fields;
        if changed {
            tx.query(
                "UPDATE contacts SET name = $2, role = $3, phone = $4, email = $5, note = $6,
                 version = $7 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.name)
            .bind(&fields.role)
            .bind(&fields.phone)
            .bind(&fields.email)
            .bind(&fields.note)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
        }
        let audience = contact_audience(&mut tx, &found, owner).await?;
        // Without a change the transaction is dropped, which gives the version back.
        if changed {
            tx.commit().await?;
        }
        Ok(ContactChange {
            contact: found,
            audience,
            changed,
        })
    }

    /// Deletes a contact, leaving an empty record. Deleting one that is
    /// already deleted changes nothing. [`StoreError::NoSuchContact`] for one
    /// `user` cannot see.
    pub async fn delete_contact(&self, user: UserId, id: u64) -> Result<ContactChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_contact_version(&mut tx).await?;
        let (mut found, owner) = visible_contact(&mut tx, user, id).await?;
        let changed = !found.deleted;
        if changed {
            tx.query(
                "UPDATE contacts SET name = '', role = NULL, phone = NULL, email = NULL,
                 note = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = ContactFields::default();
            found.deleted = true;
            found.version = from_db(version);
        }
        let audience = contact_audience(&mut tx, &found, owner).await?;
        if changed {
            tx.commit().await?;
        }
        Ok(ContactChange {
            contact: found,
            audience,
            changed,
        })
    }

    /// The contacts `user` can see, deleted ones too, with a version above
    /// `since`, lowest version first, and the highest version assigned.
    pub async fn contacts_since(&self, user: UserId, since: u64) -> Result<ContactsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM contact_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {CONTACT_COLUMNS} FROM contacts t
             WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let contacts = rows
            .iter()
            .map(contact)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ContactsResponse {
            contacts,
            head: from_db(head),
        })
    }

    /// Creates the item, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the item it made
    /// first, as it is now. A household item needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    pub async fn create_item(&self, user: UserId, new: &CreateItem) -> Result<ItemChange> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // Locks the head first, as for tasks.
        let version = next_item_version(&mut tx).await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ITEM_COLUMNS}, t.owner_id FROM item_keys k
             JOIN items t ON t.id = k.item_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            let found = item(&row)?;
            let owner: i64 = row.try_get("owner_id")?;
            let audience = item_audience(&mut tx, &found, owner).await?;
            return Ok(ItemChange {
                item: found,
                audience,
                changed: false,
            });
        }
        let household = match new.space {
            TaskSpace::Personal => None,
            TaskSpace::Household(id) => {
                membership(&mut tx, user, to_db(id)).await?;
                Some(to_db(id))
            }
        };
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
            "INSERT INTO items AS t (owner_id, household_id, name, place, quantity, note, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {ITEM_COLUMNS}"
        )))
            .bind(me)
            .bind(household)
            .bind(&f.name)
            .bind(&f.place)
            .bind(i32::try_from(f.quantity).unwrap_or(i32::MAX))
            .bind(&f.note)
            .bind(version)
            .fetch_one()
            .await?;
        let created = item(&row)?;
        tx.query("INSERT INTO item_keys (user_id, key, item_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        let audience = item_audience(&mut tx, &created, me).await?;
        tx.commit().await?;
        Ok(ItemChange {
            item: created,
            audience,
            changed: true,
        })
    }

    /// Replaces the fields of a item. Whoever can see it may; the last
    /// change to arrive wins. Writing what is already there changes nothing.
    /// [`StoreError::NoSuchItem`] for one `user` cannot see or that was
    /// deleted.
    pub async fn update_item(
        &self,
        user: UserId,
        id: u64,
        fields: &ItemFields,
    ) -> Result<ItemChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_item_version(&mut tx).await?;
        let (mut found, owner) = visible_item(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchItem);
        }
        let changed = found.fields != *fields;
        if changed {
            tx.query(
                "UPDATE items SET name = $2, place = $3, quantity = $4, note = $5,
                 version = $6 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.name)
            .bind(&fields.place)
            .bind(i32::try_from(fields.quantity).unwrap_or(i32::MAX))
            .bind(&fields.note)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
        }
        let audience = item_audience(&mut tx, &found, owner).await?;
        // Without a change the transaction is dropped, which gives the version back.
        if changed {
            tx.commit().await?;
        }
        Ok(ItemChange {
            item: found,
            audience,
            changed,
        })
    }

    /// Deletes a item, leaving an empty record. Deleting one that is
    /// already deleted changes nothing. [`StoreError::NoSuchItem`] for one
    /// `user` cannot see.
    pub async fn delete_item(&self, user: UserId, id: u64) -> Result<ItemChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_item_version(&mut tx).await?;
        let (mut found, owner) = visible_item(&mut tx, user, id).await?;
        let changed = !found.deleted;
        if changed {
            tx.query(
                "UPDATE items SET name = '', place = NULL, quantity = 0,
                 note = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = ItemFields::default();
            found.deleted = true;
            found.version = from_db(version);
        }
        let audience = item_audience(&mut tx, &found, owner).await?;
        if changed {
            tx.commit().await?;
        }
        Ok(ItemChange {
            item: found,
            audience,
            changed,
        })
    }

    /// The items `user` can see, deleted ones too, with a version above
    /// `since`, lowest version first, and the highest version assigned.
    pub async fn items_since(&self, user: UserId, since: u64) -> Result<ItemsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM item_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ITEM_COLUMNS} FROM items t
             WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let items = rows
            .iter()
            .map(item)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ItemsResponse {
            items,
            head: from_db(head),
        })
    }

    /// Creates the note, with the next version, for `user`. The same `key`
    /// from the same user again changes nothing and returns the note it made
    /// first, as it is now. A household note needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    pub async fn create_note(&self, user: UserId, new: &CreateNote) -> Result<NoteChange> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        // Locks the head first, so that creates with one key run one at a time
        // and versions follow commit order.
        let version = next_note_version(&mut tx).await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {NOTE_COLUMNS}, t.owner_id FROM note_keys k
             JOIN notes t ON t.id = k.note_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            let found = note(&row)?;
            let owner: i64 = row.try_get("owner_id")?;
            let audience = audience(&mut tx, found.space, owner).await?;
            return Ok(NoteChange {
                note: found,
                audience,
                changed: false,
            });
        }
        let household = match new.space {
            TaskSpace::Personal => None,
            TaskSpace::Household(id) => {
                membership(&mut tx, user, to_db(id)).await?;
                Some(to_db(id))
            }
        };
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO notes AS t (owner_id, household_id, title, body, created, version)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING {NOTE_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&new.title)
            .bind(&new.text)
            .bind(to_db(new.created))
            .bind(version)
            .fetch_one()
            .await?;
        let created = note(&row)?;
        tx.query("INSERT INTO note_keys (user_id, key, note_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        let audience = audience(&mut tx, created.space, me).await?;
        tx.commit().await?;
        Ok(NoteChange {
            note: created,
            audience,
            changed: true,
        })
    }

    /// Replaces title and text of a note `user` can see. The last change to
    /// arrive wins. Setting what is already there changes nothing.
    /// [`StoreError::NoSuchNote`] for a note `user` cannot see or that is
    /// deleted.
    pub async fn update_note(&self, user: UserId, id: u64, to: &UpdateNote) -> Result<NoteChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_note_version(&mut tx).await?;
        let row = tx.query(AssertSqlSafe(format!(
            "SELECT {NOTE_COLUMNS}, t.owner_id FROM notes t WHERE t.id = $2 AND {NOTE_VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchNote)?;
        let mut found = note(&row)?;
        if found.deleted {
            return Err(StoreError::NoSuchNote);
        }
        let owner: i64 = row.try_get("owner_id")?;
        let changed = found.title != to.title || found.text != to.text;
        if changed {
            tx.query("UPDATE notes SET title = $2, body = $3, version = $4 WHERE id = $1")
                .bind(to_db(id))
                .bind(&to.title)
                .bind(&to.text)
                .bind(version)
                .execute()
                .await?;
            found.title = to.title.clone();
            found.text = to.text.clone();
            found.version = from_db(version);
        }
        let audience = audience(&mut tx, found.space, owner).await?;
        // Without a change the transaction is dropped, which gives the version
        // back.
        if changed {
            tx.commit().await?;
        }
        Ok(NoteChange {
            note: found,
            audience,
            changed,
        })
    }

    /// Deletes a note `user` can see. Deleting a deleted note changes nothing.
    pub async fn delete_note(&self, user: UserId, id: u64) -> Result<NoteChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_note_version(&mut tx).await?;
        let row = tx.query(AssertSqlSafe(format!(
            "SELECT {NOTE_COLUMNS}, t.owner_id FROM notes t WHERE t.id = $2 AND {NOTE_VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchNote)?;
        let mut found = note(&row)?;
        let owner: i64 = row.try_get("owner_id")?;
        let changed = !found.deleted;
        if changed {
            tx.query(
                "UPDATE notes SET title = NULL, body = NULL, deleted = true, version = $2
                 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.title = None;
            found.text = None;
            found.deleted = true;
            found.version = from_db(version);
        }
        let audience = audience(&mut tx, found.space, owner).await?;
        if changed {
            tx.commit().await?;
        }
        Ok(NoteChange {
            note: found,
            audience,
            changed,
        })
    }

    /// The notes `user` can see with a version above `since`, deleted ones
    /// included, lowest version first, and the highest version assigned.
    pub async fn notes_since(&self, user: UserId, since: u64) -> Result<NotesResponse> {
        let mut tx = conn()?.begin().await?;
        // The head first, and only versions up to it, as for tasks.
        let head: i64 = tx
            .query("SELECT head FROM note_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {NOTE_COLUMNS} FROM notes t
             WHERE t.version > $2 AND t.version <= $3 AND {NOTE_VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let notes = rows
            .iter()
            .map(note)
            .collect::<core::result::Result<_, _>>()?;
        Ok(NotesResponse {
            notes,
            head: from_db(head),
        })
    }

    /// Creates an entry for `user`; the same `key` again returns the first.
    /// A household entry needs `user` to be a member
    /// ([`StoreError::NoSuchHousehold`]).
    pub async fn create_entry(&self, user: UserId, new: &CreateEntry) -> Result<EntryChange> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_entry_version(&mut tx).await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ENTRY_COLUMNS} FROM calendar_keys k
             JOIN calendar_entries e ON e.id = k.entry_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            let found = entry(&row)?;
            let audience = entry_audience(&mut tx, &found).await?;
            return Ok(EntryChange {
                entry: found,
                audience,
                changed: false,
            });
        }
        let household = match new.space {
            TaskSpace::Personal => None,
            TaskSpace::Household(id) => {
                membership(&mut tx, user, to_db(id)).await?;
                Some(to_db(id))
            }
        };
        let row = tx
            .query(AssertSqlSafe(format!(
            "INSERT INTO calendar_entries AS e (owner_id, household_id, title, color, day, version)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING {ENTRY_COLUMNS}"
        )))
            .bind(me)
            .bind(household)
            .bind(&new.title)
            .bind(&new.color)
            .bind(&new.day)
            .bind(version)
            .fetch_one()
            .await?;
        let created = entry(&row)?;
        tx.query("INSERT INTO calendar_keys (user_id, key, entry_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        let audience = entry_audience(&mut tx, &created).await?;
        tx.commit().await?;
        Ok(EntryChange {
            entry: created,
            audience,
            changed: true,
        })
    }

    /// Changes title, colour and day, for whoever can see the entry. The last
    /// change to arrive wins. [`StoreError::NoSuchEntry`] for an entry `user`
    /// cannot see, and for a deleted one.
    pub async fn update_entry(
        &self,
        user: UserId,
        id: u64,
        to: &UpdateEntry,
    ) -> Result<EntryChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_entry_version(&mut tx).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ENTRY_COLUMNS} FROM calendar_entries e
             WHERE e.id = $2 AND NOT e.deleted AND {ENTRY_VISIBLE_TO}"
            )))
            .bind(to_db(user.0))
            .bind(to_db(id))
            .fetch_optional()
            .await?
            .ok_or(StoreError::NoSuchEntry)?;
        let mut found = entry(&row)?;
        let changed = (&found.title, &found.color, &found.day) != (&to.title, &to.color, &to.day);
        if changed {
            tx.query(
                "UPDATE calendar_entries SET title = $2, color = $3, day = $4, version = $5
                 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&to.title)
            .bind(&to.color)
            .bind(&to.day)
            .bind(version)
            .execute()
            .await?;
            found.title.clone_from(&to.title);
            found.color.clone_from(&to.color);
            found.day.clone_from(&to.day);
            found.version = from_db(version);
        }
        let audience = entry_audience(&mut tx, &found).await?;
        if changed {
            tx.commit().await?;
        }
        Ok(EntryChange {
            entry: found,
            audience,
            changed,
        })
    }

    /// Deletes an entry, for whoever can see it. Deleting it again changes
    /// nothing.
    pub async fn delete_entry(&self, user: UserId, id: u64) -> Result<EntryChange> {
        let mut tx = conn()?.begin().await?;
        let version = next_entry_version(&mut tx).await?;
        let row = tx.query(AssertSqlSafe(format!(
            "SELECT {ENTRY_COLUMNS} FROM calendar_entries e WHERE e.id = $2 AND {ENTRY_VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchEntry)?;
        let mut found = entry(&row)?;
        let changed = !found.deleted;
        if changed {
            // A tombstone keeps nothing of what the entry said.
            tx.query(
                "UPDATE calendar_entries SET deleted = true, title = '', version = $2
                 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.deleted = true;
            found.title.clear();
            found.version = from_db(version);
        }
        let audience = entry_audience(&mut tx, &found).await?;
        if changed {
            tx.commit().await?;
        }
        Ok(EntryChange {
            entry: found,
            audience,
            changed,
        })
    }

    /// The entries `user` can see with a version above `since`, deleted ones
    /// included, lowest version first, and the highest version assigned.
    pub async fn entries_since(&self, user: UserId, since: u64) -> Result<CalendarResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM calendar_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {ENTRY_COLUMNS} FROM calendar_entries e
             WHERE e.version > $2 AND e.version <= $3 AND {ENTRY_VISIBLE_TO} ORDER BY e.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let entries = rows
            .iter()
            .map(entry)
            .collect::<core::result::Result<_, _>>()?;
        Ok(CalendarResponse {
            entries,
            head: from_db(head),
        })
    }

    /// Atomically deduplicates on (author, nonce), assigns the next sequence
    /// number and stores the message.
    pub async fn insert_message(&self, message: NewMessage) -> Result<Inserted> {
        let mut tx = conn()?.begin().await?;
        // Locks the row until commit, which serialises every insert.
        let head: i64 = tx
            .query("SELECT head FROM event_head WHERE id = 1 FOR UPDATE")
            .fetch_one()
            .await?
            .try_get("head")?;

        let existing = tx
            .query(
                "SELECT m.seq, m.channel_id, m.author_id, u.public_name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.author_id = $1 AND m.nonce = $2",
            )
            .bind(to_db(message.author.id.0))
            .bind(message.nonce)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(Inserted::Duplicate(sequenced(&row)?));
        }

        let channel = tx
            .query("SELECT 1 FROM channels WHERE id = $1")
            .bind(to_db(message.channel.0))
            .fetch_optional()
            .await?;
        if channel.is_none() {
            return Err(StoreError::UnknownChannel);
        }

        let seq = head + 1;
        tx.query("UPDATE event_head SET head = $1 WHERE id = 1")
            .bind(seq)
            .execute()
            .await?;
        tx.query(
            "INSERT INTO messages (seq, channel_id, author_id, nonce, body, sent_at_ms)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(seq)
        .bind(to_db(message.channel.0))
        .bind(to_db(message.author.id.0))
        .bind::<Uuid>(message.nonce)
        .bind(&message.text)
        .bind(to_db(message.sent_at_ms))
        .execute()
        .await?;
        // The author goes by the current handle, which may be newer than the
        // one their connection started with.
        let name: String = tx
            .query("SELECT public_name FROM users WHERE id = $1")
            .bind(to_db(message.author.id.0))
            .fetch_one()
            .await?
            .try_get("public_name")?;
        tx.commit().await?;

        let seq = from_db(seq);
        Ok(Inserted::Created(Sequenced {
            seq,
            msg: Message {
                id: MessageId(seq),
                channel: message.channel,
                author: User {
                    name,
                    ..message.author
                },
                text: message.text,
                sent_at_ms: message.sent_at_ms,
                nonce: message.nonce,
            },
        }))
    }

    /// Highest sequence number assigned, or 0.
    pub async fn head(&self) -> Result<u64> {
        let row = conn()?
            .query("SELECT head FROM event_head WHERE id = 1")
            .fetch_one()
            .await?;
        Ok(from_db(row.try_get("head")?))
    }

    /// The newest `limit` messages of a channel older than `before`, oldest
    /// first, and whether still older ones exist.
    pub async fn history(
        &self,
        channel: ChannelId,
        before: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<Sequenced>, bool)> {
        if !self.channel_exists(channel).await? {
            return Err(StoreError::UnknownChannel);
        }
        // One extra row reveals whether older messages exist.
        let rows = conn()?
            .query(
                "SELECT m.seq, m.channel_id, m.author_id, u.public_name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.channel_id = $1 AND m.seq < $2
             ORDER BY m.seq DESC LIMIT $3",
            )
            .bind(to_db(channel.0))
            .bind(before.map_or(i64::MAX, to_db))
            .bind(i64::from(limit) + 1)
            .fetch_all()
            .await?;
        let mut page = all(&rows)?;
        let has_more = page.len() > limit as usize;
        page.truncate(limit as usize);
        page.reverse();
        Ok((page, has_more))
    }

    /// Up to `limit` messages of any channel with a sequence number above
    /// `after`, oldest first.
    pub async fn events_after(&self, after: u64, limit: u32) -> Result<Vec<Sequenced>> {
        let rows = conn()?
            .query(
                "SELECT m.seq, m.channel_id, m.author_id, u.public_name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.seq > $1
             ORDER BY m.seq LIMIT $2",
            )
            .bind(to_db(after))
            .bind(i64::from(limit))
            .fetch_all()
            .await?;
        all(&rows)
    }
}
