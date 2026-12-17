use serde::{Deserialize, Serialize};

/// Machine-readable error codes used in REST error bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Unauthorized,
    VersionMismatch,
    UnknownChannel,
    BadRequest,
    EmptyMessage,
    MessageTooLong,
    RateLimited,
    /// Crafting needs items the pocket does not hold.
    NotEnoughMaterials,
    Internal,
    /// Wrong password or unknown email. The two are never told apart.
    InvalidCredentials,
    /// Registration needs an invite.
    RegistrationClosed,
    EmailTaken,
    InvalidEmail,
    WeakPassword,
    /// Also the answer for something the caller may not see.
    NotFound,
    /// Someone else has that handle.
    HandleTaken,
    InvalidHandle,
    /// A name that is empty where one is required, or too long.
    InvalidName,
    /// Not a date, or too long ago.
    InvalidBirthday,
    BirthdayInFuture,
    /// An unusable language or region setting.
    InvalidSetting,
    PictureTooLarge,
    NotAnImage,
    /// No invite has that token.
    InviteUnknown,
    InviteUsed,
    InviteExpired,
    InviteCancelled,
    /// A household's owner cannot leave while others are members of it.
    OwnerMustStay,
    /// Only an owner of the household may do that.
    NotOwner,
    /// An assignee who is not a member of the task's household, or any
    /// assignee on a personal task.
    InvalidAssignee,
    /// Not a date.
    InvalidDueDay,
    /// A task note that is too long.
    NoteTooLong,
    /// An email address of a contact that cannot be one.
    InvalidContactEmail,
    /// A phone number of a contact that cannot be one.
    InvalidContactPhone,
    /// A role, phone number or note of a contact that is too long.
    ContactFieldTooLong,
    /// A place or note of an inventory item that is too long.
    ItemFieldTooLong,
    /// An inventory item with a quantity below 1 or above the largest allowed.
    InvalidItemQuantity,
    /// A note with neither a title nor text.
    NoteEmpty,
    /// A note text that is too long.
    NoteTextTooLong,
    /// A recurring task needs an interval of 1 to 365 days, and has no due day
    /// or assignee; a task that does not recur has no interval.
    InvalidInterval,
    /// An entry colour that is not one of the offered ones.
    InvalidColor,
    /// A wish link that is not an `http` or `https` address.
    InvalidLink,
    /// A wish that names a person of another space, or one that is gone.
    InvalidPerson,
    /// A meal with a bad day, slot or servings, or a plan or recipe of another space.
    InvalidMeal,
    /// An expense with a bad amount, day or note, or a category of another space.
    InvalidExpense,
    /// A receipt whose items do not add up when converted, that is too long, or that cannot change any more.
    InvalidReceipt,
    /// A saving entry for a goal that is not there, or a withdrawal of more than it holds.
    InvalidSaving,
    /// A split whose percentages do not add up to 100, or that names a person twice.
    InvalidSplit,
    /// A currency the server does not offer.
    InvalidCurrency,
    /// A leftover before its cooking meal, with another recipe, or a cooking meal that would break its leftovers.
    MealPrep,
    /// A day range that is not valid, or in which nothing is planned.
    InvalidRange,
    /// A shopping item moved to a shop whose identifier is not valid.
    InvalidShop,
    /// A shopping item on a list of another space, or one that is gone.
    InvalidList,
    /// A file larger than the server accepts.
    FileTooLarge,
    /// A file of a type the server does not accept.
    FileTypeNotAllowed,
    /// A folder of another space, or one that is gone.
    InvalidFolder,
    /// A recipe with a bad title, text, number or too many rows.
    InvalidRecipe,
    /// A recipe amount that is not a number above 0.
    InvalidAmount,
    /// A recipe unit that is not in the list.
    InvalidUnit,
    /// A recipe tag that is not in the list, or a second meal tag.
    InvalidTag,
    /// The admin has not set up the AI the request needs.
    AiNotSetUp,
    /// The AI did not answer, or gave an answer that cannot be used.
    AiFailed,
    /// A video link of a platform that cannot be imported from.
    UnsupportedVideo,
    /// Text to import that is longer than the server reads.
    ImportTextTooLong,
    /// The server has no `SECRETS_KEY`, so it saves no secret. No route answers
    /// with it yet; it is for the first feature that saves one on a person's behalf.
    SecretsKeyMissing,
    /// A dungeon that is not open yet, or a team below its level.
    DungeonLocked,
    /// A battle turn that was already played or is not the next one.
    StaleTurn,
    /// The server is not a Hub, or an instance is not connected to one.
    HubUnavailable,
    /// A Hub call with no valid signature, an old time or a nonce used before.
    BadSignature,
    /// The Hub banned the instance.
    InstanceBanned,
    /// The domain check of an instance failed, or it has not passed yet.
    DomainCheckFailed,
    /// The instance is still in probation, so ranked play is closed to it.
    NotRanked,
    /// Data an instance sent that cannot be true, such as stats above a level.
    Implausible,
    /// The person has not opted in to the Hub, or to what the request shares.
    NotOptedIn,
    /// A reward or gift that was claimed already, or is not ready.
    AlreadyClaimed,
    /// Only friends at the Hub may do that.
    NotFriends,
    /// The daily limit of that action is reached.
    DailyLimit,
    /// A code added by a newer peer.
    #[serde(other)]
    Unknown,
}

/// Body of every non-2xx REST response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}
