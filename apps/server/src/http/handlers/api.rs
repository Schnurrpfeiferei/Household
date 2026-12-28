//! The REST handlers. Each is a thin wrapper over a [`HouseholdService`] method.

use crate::protocol::activity::{ActivityQuery, ActivityResponse};
use crate::protocol::ai::{AiJobSettings, AiJobState, AiSettingsResponse};
use crate::protocol::avatar::{AvatarLook, AvatarResponse, SetWornRequest};
use crate::protocol::battle::{Battle, DungeonsResponse, StartBattle, TurnRequest};
use crate::protocol::boost::{BoostResult, BoostsResponse, UseBoostRequest};
use crate::protocol::calendar::{
    CalendarEntry, CalendarQuery, CalendarResponse, CreateEntry, UpdateEntry,
};
use crate::protocol::contact::{
    Contact, ContactsQuery, ContactsResponse, CreateContact, UpdateContact,
};
use crate::protocol::document::{
    CreateFolder, Document, DocumentsResponse, Folder, FolderDeleted, UpdateDocument, UpdateFolder,
    UploadQuery, download_name,
};
use crate::protocol::house::{
    CraftRequest, CraftResponse, HouseLayout, HouseResponse, VisitResponse,
};
use crate::protocol::household::{
    CreateHouseholdRequest, Household, HouseholdDetails, HouseholdInviteRequest,
    HouseholdsResponse, InvitePreview,
};
use crate::protocol::import::{CreateImport, ImportJob, PhotoQuery};
use crate::protocol::inventory::{CreateItem, Item, ItemsQuery, ItemsResponse, UpdateItem};
use crate::protocol::meal::{
    AddPlanToList, CreateMeal, CreateMealPlan, Meal, MealPlan, MealPlansResponse, MealsResponse,
    UpdateMeal, UpdateMealPlan,
};
use crate::protocol::money::{
    Bill, BillsResponse, Budget, BudgetsResponse, CreateBill, CreateBudget, CreateExpense,
    CreateExpenseCategory, CreateReceipt, CreateReceiptRead, CreateSavingEntry, CreateSavingGoal,
    Currency, CurrencyQuery, Expense, ExpenseCategoriesResponse, ExpenseCategory, ExpensesResponse,
    Paid, PayBill, Receipt, ReceiptsResponse, SavingEntriesResponse, SavingEntry, SavingGoal,
    SavingGoalsResponse, SetCurrency, UpdateBill, UpdateBudget, UpdateExpense,
    UpdateExpenseCategory, UpdateReceipt, UpdateSavingGoal,
};
use crate::protocol::note::{CreateNote, Note, NotesQuery, NotesResponse, UpdateNote};
use crate::protocol::pantry::{AddStaple, PantryQuery, PantryResponse, ResetPantry, Staple};
use crate::protocol::profile::{Picture, Profile, ProfileUpdate};
use crate::protocol::quest::{
    ChestsResponse, CreaturesResponse, OpenedChest, QuestsResponse, SetCompanionRequest,
};
use crate::protocol::recipe::{
    CompleteRecipe, CreateRecipe, Recipe, RecipeAddition, RecipesResponse, UpdateRecipe,
};
use crate::protocol::rest::{
    ChangePasswordRequest, ChannelsResponse, CheckInviteRequest, CreateInviteRequest,
    CreatedInvite, HistoryQuery, HistoryResponse, InvitesResponse, LoginRequest, LoginResponse,
    RegisterRequest, SendRequest, ServerSettings, SessionQuery, SessionResponse,
};
use crate::protocol::secret::{SecretChange, SecretState, SecretsResponse};
use crate::protocol::shopping::{
    AddRecipe, AddRecipeResponse as AddedToList, AddRecipeResponse, CreateShoppingItem,
    CreateShoppingList, ShoppingItem, ShoppingItemsResponse, ShoppingList, ShoppingListsResponse,
    UpdateShoppingItem, UpdateShoppingList,
};
use crate::protocol::task::{
    CheckTask, CreateTask, SetTaskDone, Task, TasksQuery, TasksResponse, UpdateTask,
};
use crate::protocol::town::{TownLayout, TownResponse};
use crate::protocol::wishlist::{
    CreatePerson, CreateWish, PeopleResponse, Person, SinceQuery, UpdatePerson, UpdateWish, Wish,
    WishesResponse,
};
use crate::protocol::world::{GatherRequest, GatherResponse, PocketResponse};
use crate::protocol::{
    ChannelId, ErrorCode, MIN_PROTOCOL_VERSION, PROTOCOL_VERSION, Sequenced, UserId,
};
use laravel::axum::Json;
use laravel::axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use laravel::axum::extract::{Path, Query};
use laravel::container::Inject;
use laravel::http::{IntoResponse, Response, StatusCode};

use crate::http::error::{ApiFailure, error_response};
use crate::http::extract::{Bearer, Maybe};
use crate::services::{HouseholdService, ServiceError};

/// Why a sign-in or registration failed.
pub enum SignInFailure {
    /// Clients before protocol version 2 sign in with a user name only. Their
    /// request does not parse; tell them to update instead of failing silently.
    Outdated,
    Service(ServiceError),
}

impl From<ServiceError> for SignInFailure {
    fn from(error: ServiceError) -> Self {
        Self::Service(error)
    }
}

impl From<JsonRejection> for SignInFailure {
    fn from(rejection: JsonRejection) -> Self {
        tracing::debug!(%rejection, "unreadable sign-in request");
        Self::Outdated
    }
}

impl IntoResponse for SignInFailure {
    fn into_response(self) -> Response {
        match self {
            Self::Outdated => error_response(
                StatusCode::UPGRADE_REQUIRED,
                ErrorCode::VersionMismatch,
                "this app is too old for this server, please update it".to_owned(),
            ),
            Self::Service(error) => ApiFailure(error).into_response(),
        }
    }
}

pub async fn login(
    chat: Inject<HouseholdService>,
    request: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, SignInFailure> {
    let Json(request) = request?;
    Ok(Json(chat.login(&request.email, &request.password).await?))
}

pub async fn register(
    chat: Inject<HouseholdService>,
    request: Result<Json<RegisterRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, SignInFailure> {
    let Json(request) = request?;
    Ok(Json(
        chat.register(&request.email, &request.password, request.invite.as_deref())
            .await?,
    ))
}

pub async fn logout(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<StatusCode, ApiFailure> {
    chat.logout(&token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_password(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<StatusCode, ApiFailure> {
    chat.change_password(&token, &request.current_password, &request.new_password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn settings(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<ServerSettings>, ApiFailure> {
    Ok(Json(chat.settings(&token).await?))
}

pub async fn update_settings(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    body: Result<Json<ServerSettings>, JsonRejection>,
) -> Result<Json<ServerSettings>, ApiFailure> {
    // Who is asking comes first: only the admin learns that a body is wrong.
    chat.require_admin(&token).await?;
    let Json(settings) = body.map_err(|rejection| {
        tracing::debug!(%rejection, "unreadable settings");
        ServiceError::BadRequest
    })?;
    Ok(Json(chat.update_settings(&token, settings).await?))
}

pub async fn secrets(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<SecretsResponse>, ApiFailure> {
    Ok(Json(chat.secrets(&token).await?))
}

pub async fn change_secret(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    name: Result<Path<String>, PathRejection>,
    body: Result<Json<SecretChange>, JsonRejection>,
) -> Result<Json<SecretState>, ApiFailure> {
    // Who is asking comes first: only the admin learns that a body is wrong.
    chat.require_admin(&token).await?;
    let Path(name) = name.map_err(|_| ServiceError::NotFound)?;
    // The rejection is not logged: it could quote the body, which holds the secret.
    let Json(change) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.change_secret(&token, &name, change).await?))
}

pub async fn ai_settings(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<AiSettingsResponse>, ApiFailure> {
    Ok(Json(chat.ai_settings(&token).await?))
}

pub async fn update_ai_job(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    job: Result<Path<String>, PathRejection>,
    body: Result<Json<AiJobSettings>, JsonRejection>,
) -> Result<Json<AiJobState>, ApiFailure> {
    // Who is asking comes first: only the admin learns that a body is wrong.
    chat.require_admin(&token).await?;
    let Path(job) = job.map_err(|_| ServiceError::NotFound)?;
    let Json(settings) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_ai_job(&token, &job, settings).await?))
}

pub async fn create_import(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateImport>, JsonRejection>,
) -> Result<Json<ImportJob>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_import(&token, request).await?))
}

/// A photo to read: the picture is the body.
pub async fn create_photo_import(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<PhotoQuery>, QueryRejection>,
    body: laravel::axum::body::Bytes,
) -> Result<Json<ImportJob>, ApiFailure> {
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.create_photo_import(&token, query, &body).await?))
}

pub async fn create_receipt_read(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateReceiptRead>, JsonRejection>,
) -> Result<Json<Receipt>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_receipt_read(&token, request).await?))
}

pub async fn import_job(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<ImportJob>, ApiFailure> {
    let Path(id) = path.map_err(|_| ServiceError::NotFound)?;
    Ok(Json(chat.import_job(&token, id).await?))
}

pub async fn check_invite(
    chat: Inject<HouseholdService>,
    body: Result<Json<CheckInviteRequest>, JsonRejection>,
) -> Result<StatusCode, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    chat.check_invite(&request.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn invites(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<InvitesResponse>, ApiFailure> {
    Ok(Json(chat.invites(&token).await?))
}

pub async fn create_invite(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    body: Result<Json<CreateInviteRequest>, JsonRejection>,
) -> Result<Json<CreatedInvite>, ApiFailure> {
    chat.require_admin(&token).await?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_invite(&token, request.valid_days).await?))
}

pub async fn cancel_invite(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    id: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    // Also for an id that is not a number, so that others learn nothing.
    chat.require_admin(&token).await?;
    let Path(id) = id.map_err(|_| ServiceError::NotFound)?;
    chat.cancel_invite(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn households(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<HouseholdsResponse>, ApiFailure> {
    Ok(Json(chat.households(&token).await?))
}

pub async fn create_household(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateHouseholdRequest>, JsonRejection>,
) -> Result<Json<Household>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_household(&token, &request.name).await?))
}

/// The ids of a path. Anything that is not a number names nothing.
fn ids<T>(path: Result<Path<T>, PathRejection>) -> Result<T, ServiceError> {
    path.map(|Path(ids)| ids)
        .map_err(|_| ServiceError::NotFound)
}

pub async fn read_household(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<HouseholdDetails>, ApiFailure> {
    Ok(Json(chat.household(&token, ids(path)?).await?))
}

pub async fn remove_member(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<(u64, u64)>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    let (id, user) = ids(path)?;
    chat.remove_member(&token, id, UserId(user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_household_invite(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<CreateInviteRequest>, JsonRejection>,
) -> Result<Json<CreatedInvite>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.create_household_invite(&token, id, request.valid_days)
            .await?,
    ))
}

pub async fn cancel_household_invite(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<(u64, u64)>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    let (id, invite) = ids(path)?;
    chat.cancel_household_invite(&token, id, invite).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn preview_household_invite(
    chat: Inject<HouseholdService>,
    body: Result<Json<HouseholdInviteRequest>, JsonRejection>,
) -> Result<Json<InvitePreview>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.preview_household_invite(&request.token).await?))
}

pub async fn accept_household_invite(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<HouseholdInviteRequest>, JsonRejection>,
) -> Result<Json<Household>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.accept_household_invite(&token, &request.token).await?,
    ))
}

pub async fn not_found() -> ApiFailure {
    ApiFailure(ServiceError::NotFound)
}

pub async fn read_profile(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Profile>, ApiFailure> {
    Ok(Json(chat.profile(&token).await?))
}

/// A body that cannot be read is a bad request, not an outdated client.
fn unreadable(rejection: &JsonRejection) -> ServiceError {
    tracing::debug!(status = %rejection.status(), "unreadable request");
    ServiceError::BadRequest
}

pub async fn update_profile(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<ProfileUpdate>, JsonRejection>,
) -> Result<Json<Profile>, ApiFailure> {
    let Json(change) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_profile(&token, change).await?))
}

pub async fn picture(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Picture>, ApiFailure> {
    Ok(Json(chat.picture(&token).await?))
}

pub async fn member_picture(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Picture>, ApiFailure> {
    Ok(Json(chat.picture_of(&token, UserId(ids(path)?)).await?))
}

pub async fn set_picture(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<Picture>, JsonRejection>,
) -> Result<Json<Profile>, ApiFailure> {
    let Json(picture) = body.map_err(|rejection| {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ServiceError::PictureTooLarge
        } else {
            unreadable(&rejection)
        }
    })?;
    Ok(Json(chat.set_picture(&token, picture).await?))
}

pub async fn remove_picture(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Profile>, ApiFailure> {
    Ok(Json(chat.remove_picture(&token).await?))
}

pub async fn channels(
    chat: Inject<HouseholdService>,
) -> Result<Json<ChannelsResponse>, ApiFailure> {
    let channels = chat.channels().await?;
    Ok(Json(ChannelsResponse { channels }))
}

pub async fn history(
    chat: Inject<HouseholdService>,
    Path(channel): Path<u64>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<HistoryResponse>, ApiFailure> {
    Ok(Json(chat.history(ChannelId(channel), query).await?))
}

pub async fn tasks(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<TasksQuery>, QueryRejection>,
) -> Result<Json<TasksResponse>, ApiFailure> {
    let Query(TasksQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.tasks(&token, since).await?))
}

pub async fn create_task(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateTask>, JsonRejection>,
) -> Result<Json<Task>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_task(&token, request).await?))
}

pub async fn set_task_done(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<SetTaskDone>, JsonRejection>,
) -> Result<Json<Task>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_task_done(&token, id, request.done).await?))
}

pub async fn contacts(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<ContactsQuery>, QueryRejection>,
) -> Result<Json<ContactsResponse>, ApiFailure> {
    let Query(ContactsQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.contacts(&token, since).await?))
}

pub async fn create_contact(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateContact>, JsonRejection>,
) -> Result<Json<Contact>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_contact(&token, request).await?))
}

pub async fn update_contact(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateContact>, JsonRejection>,
) -> Result<Json<Contact>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_contact(&token, id, request.fields).await?))
}

pub async fn delete_contact(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Contact>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_contact(&token, id).await?))
}

pub async fn items(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<ItemsQuery>, QueryRejection>,
) -> Result<Json<ItemsResponse>, ApiFailure> {
    let Query(ItemsQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.items(&token, since).await?))
}

pub async fn create_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateItem>, JsonRejection>,
) -> Result<Json<Item>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_item(&token, request).await?))
}

pub async fn update_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateItem>, JsonRejection>,
) -> Result<Json<Item>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_item(&token, id, request.fields).await?))
}

pub async fn delete_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Item>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_item(&token, id).await?))
}

pub async fn notes(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<NotesQuery>, QueryRejection>,
) -> Result<Json<NotesResponse>, ApiFailure> {
    let Query(NotesQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.notes(&token, since).await?))
}

pub async fn create_note(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateNote>, JsonRejection>,
) -> Result<Json<Note>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_note(&token, request).await?))
}

pub async fn update_note(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateNote>, JsonRejection>,
) -> Result<Json<Note>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_note(&token, id, request).await?))
}

pub async fn delete_note(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Note>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_note(&token, id).await?))
}

pub async fn update_task(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateTask>, JsonRejection>,
) -> Result<Json<Task>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_task(&token, id, request).await?))
}

pub async fn check_task(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<CheckTask>, JsonRejection>,
) -> Result<Json<Task>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.check_task(&token, id, request.day).await?))
}

pub async fn delete_task(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Task>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_task(&token, id).await?))
}

pub async fn calendar_entries(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<CalendarQuery>, QueryRejection>,
) -> Result<Json<CalendarResponse>, ApiFailure> {
    let Query(CalendarQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.calendar(&token, since).await?))
}

pub async fn create_entry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateEntry>, JsonRejection>,
) -> Result<Json<CalendarEntry>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_entry(&token, request).await?))
}

pub async fn update_entry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateEntry>, JsonRejection>,
) -> Result<Json<CalendarEntry>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_entry(&token, id, request).await?))
}

pub async fn delete_entry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<CalendarEntry>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_entry(&token, id).await?))
}

/// The account behind the request's token, once the client's protocol version
/// is known to be supported.
pub async fn session(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SessionQuery>, QueryRejection>,
) -> Result<Json<SessionResponse>, SignInFailure> {
    let Query(SessionQuery { version }) = query.map_err(|_| ServiceError::BadRequest)?;
    let supported = MIN_PROTOCOL_VERSION..=PROTOCOL_VERSION;
    if version.is_some_and(|version| !supported.contains(&version)) {
        return Err(SignInFailure::Outdated);
    }
    let account = chat.authenticate_account(&token).await?;
    Ok(Json(SessionResponse {
        user: account.user,
        is_admin: account.is_admin,
    }))
}

/// Whether the database answers.
pub async fn health(chat: Inject<HouseholdService>) -> StatusCode {
    if chat.healthy().await {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

pub async fn send_message(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<SendRequest>, JsonRejection>,
) -> Result<Json<Sequenced>, ApiFailure> {
    let channel = ChannelId(ids(path)?);
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.send(&token, channel, request.text, request.nonce)
            .await?,
    ))
}

pub async fn people(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<PeopleResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.people(&token, since).await?))
}

pub async fn create_person(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreatePerson>, JsonRejection>,
) -> Result<Json<Person>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_person(&token, request).await?))
}

pub async fn rename_person(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdatePerson>, JsonRejection>,
) -> Result<Json<Person>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.rename_person(&token, id, request.name).await?))
}

pub async fn delete_person(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Person>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_person(&token, id).await?))
}

pub async fn wishes(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<WishesResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.wishes(&token, since).await?))
}

pub async fn create_wish(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateWish>, JsonRejection>,
) -> Result<Json<Wish>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_wish(&token, request).await?))
}

pub async fn update_wish(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateWish>, JsonRejection>,
) -> Result<Json<Wish>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_wish(&token, id, request.fields).await?))
}

pub async fn delete_wish(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Wish>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_wish(&token, id).await?))
}

pub async fn documents(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<DocumentsResponse>, ApiFailure> {
    Ok(Json(chat.documents(&token).await?))
}

pub async fn upload_document(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<UploadQuery>, QueryRejection>,
    headers: laravel::axum::http::HeaderMap,
    body: laravel::axum::body::Bytes,
) -> Result<Json<Document>, ApiFailure> {
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    let content_type = headers
        .get(laravel::axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    Ok(Json(
        chat.upload_document(&token, query, content_type, &body)
            .await?,
    ))
}

/// The bytes as a download: never a type a browser would run or show in place.
pub async fn download_document(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<laravel::axum::response::Response, ApiFailure> {
    use laravel::axum::http::{HeaderValue, header};
    let id = ids(path)?;
    let (document, bytes) = chat.download_document(&token, id).await?;
    let name = download_name(&document.name);
    let disposition = format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{}",
        name.chars().filter(char::is_ascii).collect::<String>(),
        percent_encode(&name),
    );
    let mut response = laravel::axum::response::IntoResponse::into_response(bytes);
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(value) = HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("sandbox; default-src 'none'"),
    );
    Ok(response)
}

fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub async fn update_document(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateDocument>, JsonRejection>,
) -> Result<Json<Document>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_document(&token, id, request).await?))
}

pub async fn delete_document(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<()>, ApiFailure> {
    let id = ids(path)?;
    chat.delete_document(&token, id).await?;
    Ok(Json(()))
}

pub async fn create_folder(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateFolder>, JsonRejection>,
) -> Result<Json<Folder>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_folder(&token, request).await?))
}

pub async fn update_folder(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateFolder>, JsonRejection>,
) -> Result<Json<Folder>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_folder(&token, id, request).await?))
}

pub async fn delete_folder(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<FolderDeleted>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_folder(&token, id).await?))
}

pub async fn recipes(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<RecipesResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.recipes(&token, since).await?))
}

pub async fn create_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateRecipe>, JsonRejection>,
) -> Result<Json<Recipe>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_recipe(&token, request).await?))
}

pub async fn complete_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CompleteRecipe>, JsonRejection>,
) -> Result<Json<RecipeAddition>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.complete_recipe(&token, request).await?))
}

pub async fn update_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateRecipe>, JsonRejection>,
) -> Result<Json<Recipe>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_recipe(&token, id, request.fields).await?))
}

pub async fn delete_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Recipe>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_recipe(&token, id).await?))
}

/// Cook mode finished for a recipe. Answers 204.
pub async fn recipe_cooked(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    let id = ids(path)?;
    chat.recipe_cooked(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn shopping_lists(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<ShoppingListsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.shopping_lists(&token, since).await?))
}

pub async fn create_shopping_list(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateShoppingList>, JsonRejection>,
) -> Result<Json<ShoppingList>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_shopping_list(&token, request).await?))
}

pub async fn rename_shopping_list(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateShoppingList>, JsonRejection>,
) -> Result<Json<ShoppingList>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.rename_shopping_list(&token, id, request.name).await?,
    ))
}

pub async fn delete_shopping_list(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<ShoppingList>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_shopping_list(&token, id).await?))
}

pub async fn add_recipe_to_list(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<AddRecipe>, JsonRejection>,
) -> Result<Json<AddRecipeResponse>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.add_recipe_to_list(&token, id, request).await?))
}

pub async fn shopping_items(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<ShoppingItemsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.shopping_items(&token, since).await?))
}

pub async fn create_shopping_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateShoppingItem>, JsonRejection>,
) -> Result<Json<ShoppingItem>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_shopping_item(&token, request).await?))
}

pub async fn update_shopping_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateShoppingItem>, JsonRejection>,
) -> Result<Json<ShoppingItem>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.update_shopping_item(&token, id, request.fields)
            .await?,
    ))
}

pub async fn delete_shopping_item(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<ShoppingItem>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_shopping_item(&token, id).await?))
}

pub async fn pantry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<PantryQuery>, QueryRejection>,
) -> Result<Json<PantryResponse>, ApiFailure> {
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(
        chat.pantry(&token, query.space(), query.language).await?,
    ))
}

pub async fn add_staple(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<AddStaple>, JsonRejection>,
) -> Result<Json<Staple>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.add_staple(&token, request).await?))
}

pub async fn remove_staple(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    let id = ids(path)?;
    chat.remove_staple(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reset_pantry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<ResetPantry>, JsonRejection>,
) -> Result<Json<PantryResponse>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.reset_pantry(&token, request).await?))
}

pub async fn meal_plans(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<MealPlansResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.meal_plans(&token, since).await?))
}

pub async fn create_meal_plan(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateMealPlan>, JsonRejection>,
) -> Result<Json<MealPlan>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_meal_plan(&token, request).await?))
}

pub async fn rename_meal_plan(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateMealPlan>, JsonRejection>,
) -> Result<Json<MealPlan>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.rename_meal_plan(&token, id, request.name).await?))
}

pub async fn delete_meal_plan(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<MealPlan>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_meal_plan(&token, id).await?))
}

pub async fn add_plan_to_list(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<AddPlanToList>, JsonRejection>,
) -> Result<Json<AddedToList>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.add_plan_to_list(&token, id, request).await?))
}

pub async fn meals(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<MealsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.meals(&token, since).await?))
}

pub async fn create_meal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateMeal>, JsonRejection>,
) -> Result<Json<Meal>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_meal(&token, request).await?))
}

pub async fn update_meal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateMeal>, JsonRejection>,
) -> Result<Json<Meal>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_meal(&token, id, request.fields).await?))
}

pub async fn delete_meal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Meal>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_meal(&token, id).await?))
}

pub async fn expense_categories(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<ExpenseCategoriesResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.expense_categories(&token, since).await?))
}

pub async fn create_expense_category(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateExpenseCategory>, JsonRejection>,
) -> Result<Json<ExpenseCategory>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_expense_category(&token, request).await?))
}

pub async fn rename_expense_category(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateExpenseCategory>, JsonRejection>,
) -> Result<Json<ExpenseCategory>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.rename_expense_category(&token, id, request.name)
            .await?,
    ))
}

pub async fn delete_expense_category(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<ExpenseCategory>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_expense_category(&token, id).await?))
}

pub async fn expenses(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<ExpensesResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.expenses(&token, since).await?))
}

pub async fn create_expense(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateExpense>, JsonRejection>,
) -> Result<Json<Expense>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_expense(&token, request).await?))
}

pub async fn update_expense(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateExpense>, JsonRejection>,
) -> Result<Json<Expense>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_expense(&token, id, request.fields).await?))
}

pub async fn delete_expense(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Expense>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_expense(&token, id).await?))
}

pub async fn money_currency(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<CurrencyQuery>, QueryRejection>,
) -> Result<Json<Currency>, ApiFailure> {
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.currency(&token, query.space()).await?))
}

pub async fn set_money_currency(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<SetCurrency>, JsonRejection>,
) -> Result<Json<Currency>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_currency(&token, request).await?))
}

pub async fn budgets(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<BudgetsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.budgets(&token, since).await?))
}

pub async fn create_budget(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateBudget>, JsonRejection>,
) -> Result<Json<Budget>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_budget(&token, request).await?))
}

pub async fn update_budget(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateBudget>, JsonRejection>,
) -> Result<Json<Budget>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_budget(&token, id, request.amount).await?))
}

pub async fn delete_budget(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Budget>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_budget(&token, id).await?))
}

pub async fn bills(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<BillsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.bills(&token, since).await?))
}

pub async fn create_bill(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateBill>, JsonRejection>,
) -> Result<Json<Bill>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_bill(&token, request).await?))
}

pub async fn update_bill(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateBill>, JsonRejection>,
) -> Result<Json<Bill>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_bill(&token, id, request.fields).await?))
}

pub async fn delete_bill(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Bill>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_bill(&token, id).await?))
}

pub async fn pay_bill(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<PayBill>, JsonRejection>,
) -> Result<Json<Paid>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.pay_bill(&token, id, request).await?))
}

pub async fn saving_goals(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<SavingGoalsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.saving_goals(&token, since).await?))
}

pub async fn create_saving_goal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateSavingGoal>, JsonRejection>,
) -> Result<Json<SavingGoal>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_saving_goal(&token, request).await?))
}

pub async fn update_saving_goal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateSavingGoal>, JsonRejection>,
) -> Result<Json<SavingGoal>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        chat.update_saving_goal(&token, id, request.fields).await?,
    ))
}

pub async fn delete_saving_goal(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<SavingGoal>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_saving_goal(&token, id).await?))
}

pub async fn saving_entries(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<SavingEntriesResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.saving_entries(&token, since).await?))
}

pub async fn create_saving_entry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateSavingEntry>, JsonRejection>,
) -> Result<Json<SavingEntry>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_saving_entry(&token, request).await?))
}

pub async fn delete_saving_entry(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<SavingEntry>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_saving_entry(&token, id).await?))
}

pub async fn receipts(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<SinceQuery>, QueryRejection>,
) -> Result<Json<ReceiptsResponse>, ApiFailure> {
    let Query(SinceQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.receipts(&token, since).await?))
}

pub async fn create_receipt(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CreateReceipt>, JsonRejection>,
) -> Result<Json<Receipt>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.create_receipt(&token, request).await?))
}

pub async fn update_receipt(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateReceipt>, JsonRejection>,
) -> Result<Json<Receipt>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.update_receipt(&token, id, request.fields).await?))
}

pub async fn delete_receipt(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Receipt>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.delete_receipt(&token, id).await?))
}

pub async fn quests(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<QuestsResponse>, ApiFailure> {
    Ok(Json(chat.quests(&token).await?))
}

pub async fn chests(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<ChestsResponse>, ApiFailure> {
    Ok(Json(chat.chests(&token).await?))
}

pub async fn open_chest(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<OpenedChest>, ApiFailure> {
    let id = ids(path)?;
    Ok(Json(chat.open_chest(&token, id).await?))
}

pub async fn creatures(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<CreaturesResponse>, ApiFailure> {
    Ok(Json(chat.creatures(&token).await?))
}

pub async fn set_companion(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<SetCompanionRequest>, JsonRejection>,
) -> Result<Json<CreaturesResponse>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_companion(&token, request).await?))
}

pub async fn avatar(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<AvatarResponse>, ApiFailure> {
    Ok(Json(chat.avatar(&token).await?))
}

pub async fn set_avatar_look(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<AvatarLook>, JsonRejection>,
) -> Result<Json<AvatarResponse>, ApiFailure> {
    let Json(look) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_avatar_look(&token, look).await?))
}

pub async fn set_avatar_worn(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<SetWornRequest>, JsonRejection>,
) -> Result<Json<AvatarResponse>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_avatar_worn(&token, request).await?))
}

pub async fn boosts(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<BoostsResponse>, ApiFailure> {
    Ok(Json(chat.boosts(&token).await?))
}

pub async fn preview_boost(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<UseBoostRequest>, JsonRejection>,
) -> Result<Json<BoostResult>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.preview_boost(&token, request).await?))
}

pub async fn use_boost(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<UseBoostRequest>, JsonRejection>,
) -> Result<Json<BoostResult>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.use_boost(&token, request).await?))
}

pub async fn dungeons(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<DungeonsResponse>, ApiFailure> {
    Ok(Json(chat.dungeons(&token).await?))
}

pub async fn start_battle(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<StartBattle>, JsonRejection>,
) -> Result<Json<Battle>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.start_battle(&token, request).await?))
}

pub async fn battle(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Battle>, ApiFailure> {
    Ok(Json(chat.battle(&token, ids(path)?).await?))
}

pub async fn battle_turn(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<TurnRequest>, JsonRejection>,
) -> Result<Json<Battle>, ApiFailure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.battle_turn(&token, id, request).await?))
}

pub async fn flee_battle(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Battle>, ApiFailure> {
    Ok(Json(chat.flee_battle(&token, ids(path)?).await?))
}

pub async fn pocket(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<PocketResponse>, ApiFailure> {
    Ok(Json(chat.pocket(&token).await?))
}

pub async fn gather(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<GatherRequest>, JsonRejection>,
) -> Result<Json<GatherResponse>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.gather(&token, request).await?))
}

pub async fn house(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<HouseResponse>, ApiFailure> {
    Ok(Json(chat.house(&token).await?))
}

pub async fn set_house(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<HouseLayout>, JsonRejection>,
) -> Result<Json<HouseResponse>, ApiFailure> {
    let Json(layout) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_house(&token, layout).await?))
}

pub async fn craft(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<CraftRequest>, JsonRejection>,
) -> Result<Json<CraftResponse>, ApiFailure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.craft(&token, request).await?))
}

pub async fn activity(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<ActivityQuery>, QueryRejection>,
) -> Result<Json<ActivityResponse>, ApiFailure> {
    let Query(ActivityQuery { days }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.activity(&token, days).await?))
}

pub async fn town(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<TownResponse>, ApiFailure> {
    Ok(Json(chat.town(&token).await?))
}

pub async fn set_town(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<TownLayout>, JsonRejection>,
) -> Result<Json<TownResponse>, ApiFailure> {
    let Json(layout) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(chat.set_town(&token, layout).await?))
}

pub async fn visit_house(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<VisitResponse>, ApiFailure> {
    let Path(user) = path.map_err(|_| ServiceError::NotFound)?;
    Ok(Json(chat.visit(&token, user).await?))
}
