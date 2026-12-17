use crate::protocol::calendar::CalendarEntry;
use crate::protocol::contact::Contact;
use crate::protocol::inventory::Item;
use crate::protocol::note::Note;
use crate::protocol::task::Task;
use crate::protocol::{ChannelId, Sequenced, User, UserId, Uuid};

/// Channels every new database starts with. `migrations/` seeds the same ones.
pub const DEFAULT_CHANNELS: &[&str] = &["general", "random"];

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("unknown channel")]
    UnknownChannel,
    #[error("that email is already registered")]
    EmailTaken,
    #[error("registration needs an invite")]
    RegistrationClosed,
    #[error("that handle is taken")]
    HandleTaken,
    #[error(transparent)]
    Invite(#[from] InviteProblem),
    #[error("no such invite")]
    NoSuchInvite,
    /// Also for a household the caller is not a member of.
    #[error("not found")]
    NoSuchHousehold,
    #[error("not found")]
    NoSuchMember,
    #[error("only an owner of the household may do that")]
    NotOwner,
    #[error("an owner cannot leave while others are members")]
    OwnerMustStay,
    /// Also for a task the caller may not see.
    #[error("not found")]
    NoSuchTask,
    /// Also for a contact the caller may not see.
    #[error("not found")]
    NoSuchContact,
    /// Also for an item the caller may not see.
    #[error("not found")]
    NoSuchItem,
    /// Also for a note the caller may not see, and for one already deleted
    /// when it is to be changed.
    #[error("not found")]
    NoSuchNote,
    /// The task does not recur, or the request asks for it to.
    #[error("the task does not recur")]
    NotRecurring,
    /// Also for an entry the caller may not see, and a deleted one.
    #[error("not found")]
    NoSuchEntry,
    /// A wish for a person of another space, or one that does not exist.
    #[error("the person does not belong to the same space")]
    InvalidPerson,
    /// Also for a person or wish the caller may not see.
    #[error("not found")]
    NoSuchWishlist,
    /// Also for a document or folder the caller may not see.
    #[error("not found")]
    NoSuchDocument,
    #[error("only the uploader or an owner of the household may do that")]
    NotUploader,
    /// A document in a folder of another space, or one that is gone.
    #[error("the folder does not belong to the same space")]
    InvalidFolder,
    /// Also for a recipe the caller may not see.
    #[error("not found")]
    NoSuchRecipe,
    /// Also for a shopping list or item the caller may not see.
    #[error("not found")]
    NoSuchShopping,
    /// A staple of a pantry the caller may not use, or one that is gone.
    #[error("not found")]
    NoSuchPantry,
    /// Also for a meal plan or meal the caller may not see.
    #[error("not found")]
    NoSuchMeal,
    /// A meal in a plan of another space, or with a recipe of another space or one that is gone.
    #[error("the plan or recipe does not belong to the same space")]
    InvalidMeal,
    /// Also for an expense or expense category the caller may not see.
    #[error("not found")]
    NoSuchMoney,
    /// A saving entry for a goal of another space or one that is gone, or a
    /// withdrawal of more than the goal holds.
    #[error("the goal does not belong to the same space, or holds less than that")]
    InvalidSaving,
    /// A receipt with a category or photo of another space, one that is gone,
    /// or one that is already converted.
    #[error("the receipt cannot be saved like that")]
    InvalidReceipt,
    /// An expense with a category of another space, or one that is gone.
    #[error("the category does not belong to the same space")]
    InvalidExpense,
    /// A leftover that breaks the rules of meal prep.
    #[error("a leftover comes after its cooking meal and keeps its recipe")]
    MealPrep,
    /// No meal is planned in the days asked for.
    #[error("nothing is planned in those days")]
    EmptyRange,
    /// An item on a list of another space, or one that is gone.
    #[error("the list does not belong to the same space")]
    InvalidList,
    /// An import job that is not the caller's, or does not exist.
    #[error("not found")]
    NoSuchImport,
    /// A chest that is not the caller's, or does not exist.
    #[error("not found")]
    NoSuchChest,
    /// A creature the caller does not own, or that does not exist.
    #[error("not found")]
    NoSuchCreature,
    /// A wardrobe item the caller has not unlocked, or that does not exist.
    #[error("not found")]
    NoSuchEquipment,
    /// A boost item the caller does not have, or that does not exist.
    #[error("not found")]
    NoSuchBoost,
    /// A battle that is not the caller's, or does not exist.
    #[error("not found")]
    NoSuchBattle,
    #[error("the admin account cannot be banned or deleted")]
    AdminProtected,
    #[error("the assignee is not a member of the household")]
    InvalidAssignee,
    #[error("storage backend: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// Why an invite link does not work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InviteProblem {
    #[error("this invite link is not valid")]
    Unknown,
    #[error("this invite link was already used")]
    Used,
    #[error("this invite link has expired")]
    Expired,
    #[error("this invite link was cancelled")]
    Cancelled,
}

impl InviteProblem {
    /// What is wrong with an invite that exists. Being used outweighs being
    /// cancelled, which outweighs having expired.
    pub(crate) fn of(used: bool, cancelled: bool, expired: bool) -> Option<Self> {
        if used {
            Some(Self::Used)
        } else if cancelled {
            Some(Self::Cancelled)
        } else if expired {
            Some(Self::Expired)
        } else {
            None
        }
    }
}

/// What a working household invite offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The household's name.
    pub household: String,
    /// The public name of whoever created the invite.
    pub invited_by: String,
}

/// A person who can sign in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub user: User,
    pub is_admin: bool,
}

#[derive(Debug, Clone)]
pub struct NewMessage {
    pub channel: ChannelId,
    pub author: User,
    pub text: String,
    pub nonce: Uuid,
    pub sent_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inserted {
    Created(Sequenced),
    /// This author already used this nonce. Holds the original message.
    Duplicate(Sequenced),
}

/// A quest to store for a day.
#[derive(Debug, Clone, Copy)]
pub struct NewQuest {
    pub key: &'static str,
    pub kind: crate::protocol::quest::QuestKind,
    pub goal: u32,
    pub chest: &'static str,
}

/// A boost item a person owns, as storage keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedItem {
    pub key: String,
    pub rarity: crate::protocol::quest::Rarity,
    pub count: u32,
    pub first_at_ms: u64,
}

/// A wardrobe item a person unlocked, as storage keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockedItem {
    pub key: String,
    pub first_at_ms: u64,
}

/// What opening a chest of items gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedItem {
    pub chest: u64,
    pub chest_key: String,
    pub item: String,
    pub rarity: crate::protocol::quest::Rarity,
    pub is_new: bool,
    pub count: u32,
}

/// A task as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskChange {
    pub task: Task,
    /// Everyone who can see the task now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing: a create key used again, or
    /// a task already in the state asked for. Nothing is announced then.
    pub changed: bool,
}

/// A contact as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactChange {
    pub contact: Contact,
    /// Everyone who can see the contact now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing. Nothing is announced then.
    pub changed: bool,
}

/// An item as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemChange {
    pub item: Item,
    /// Everyone who can see the item now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing. Nothing is announced then.
    pub changed: bool,
}

/// A note as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteChange {
    pub note: Note,
    /// Everyone who can see the note now.
    pub audience: Vec<UserId>,
    /// `false` when the request changed nothing: a create key used again, the
    /// same text again, or a note already deleted. Nothing is announced then.
    pub changed: bool,
}

/// A calendar entry as it is after a change, with who has to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryChange {
    pub entry: CalendarEntry,
    /// Everyone who can see the entry.
    pub audience: Vec<UserId>,
    /// `false` when nothing changed: a create key used again, an update that
    /// matches, or a deletion of what is already deleted.
    pub changed: bool,
}

pub mod admin;
mod postgres;

pub use postgres::{
    BoardRow, ClaimedImport, ClosedHousehold, HubPlayer, LeagueEntry, NewDuel, OnlinePerson,
    PlayedTurn, Rating, ReceiptToRead, Repository, StoredBattle, StoredConnection, StoredDuel,
    StoredEvent, StoredInstance, StoredRaid, StoredTeam, StoredTrade, WeekCounts,
};
