//! REST routes and their middleware.

use std::net::{IpAddr, SocketAddr};

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use protocol::contact::{
    self, Contact, ContactsQuery, ContactsResponse, CreateContact, UpdateContact,
};
use protocol::calendar::{
    self, CalendarEntry, CalendarQuery, CalendarResponse, CreateEntry, UpdateEntry,
};
use protocol::household::{
    self, CreateHouseholdRequest, Household, HouseholdDetails, HouseholdInviteRequest,
    HouseholdsResponse, InvitePreview,
};
use protocol::note::{self, CreateNote, Note, NotesQuery, NotesResponse, UpdateNote};
use protocol::profile::{self, MAX_PICTURE_BYTES, Picture, Profile, ProfileUpdate};
use protocol::rest::{
    self, ChangePasswordRequest, ChannelsResponse, CheckInviteRequest, CreateInviteRequest,
    CreatedInvite, HistoryQuery, HistoryResponse, InvitesResponse, LoginRequest, LoginResponse,
    RegisterRequest, ServerSettings,
};
use protocol::task::{
    self, CheckTask, CreateTask, SetTaskDone, Task, TasksQuery, TasksResponse, UpdateTask,
};
use protocol::{ApiError, ChannelId, ErrorCode, UserId};
use server_core::{InviteProblem, ServiceError, StoreError};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::{AppState, ws};

/// Room for the largest picture in base64 and the JSON around it.
const MAX_PICTURE_BODY: usize = MAX_PICTURE_BYTES.div_ceil(3) * 4 + 1024;

pub(crate) fn router(state: AppState) -> Router {
    let authenticated = Router::new()
        .route(rest::CHANNELS_PATH, get(channels))
        .route(rest::LOGOUT_PATH, post(logout))
        .route(rest::PASSWORD_PATH, post(change_password))
        .route("/api/channels/{channel}/messages", get(history))
        .route(
            profile::PROFILE_PATH,
            get(read_profile).post(update_profile),
        )
        .route(
            profile::PICTURE_PATH,
            get(picture)
                .put(set_picture)
                .delete(remove_picture)
                .layer(DefaultBodyLimit::max(MAX_PICTURE_BODY)),
        )
        .route(
            household::HOUSEHOLDS_PATH,
            get(households).post(create_household),
        )
        .route(contact::CONTACTS_PATH, get(contacts).post(create_contact))
        .route(
            "/api/contacts/{contact}",
            put(update_contact).delete(delete_contact),
        )
        .route(task::TASKS_PATH, get(tasks).post(create_task))
        .route("/api/tasks/{task}", put(set_task_done).delete(delete_task))
        .route("/api/tasks/{task}/edit", put(update_task))
        .route("/api/tasks/{task}/check", post(check_task))
        .route(note::NOTES_PATH, get(notes).post(create_note))
        .route("/api/notes/{note}", put(update_note).delete(delete_note))
        .route(
            calendar::CALENDAR_PATH,
            get(calendar_entries).post(create_entry),
        )
        .route(
            "/api/calendar/{entry}",
            put(update_entry).delete(delete_entry),
        )
        .route(household::INVITE_ACCEPT_PATH, post(accept_household_invite))
        .route("/api/households/{household}", get(read_household))
        .route(
            "/api/households/{household}/members/{user}",
            delete(remove_member),
        )
        .route(
            "/api/households/{household}/invites",
            post(create_household_invite),
        )
        .route(
            "/api/households/{household}/invites/{invite}",
            delete(cancel_household_invite),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), authenticate));

    // Guessing passwords or invites and creating accounts get a tighter limit.
    let sign_in = Router::new()
        .route(rest::LOGIN_PATH, post(login))
        .route(rest::REGISTER_PATH, post(register))
        .route(rest::INVITE_CHECK_PATH, post(check_invite))
        .route(household::INVITE_CHECK_PATH, post(preview_household_invite))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_rate_limit,
        ));

    let api = Router::new()
        .merge(sign_in)
        // Not behind `authenticate`: a caller who is not the admin must get
        // the answer for a path that does not exist, signed in or not.
        // The method fallback hides the path from other methods too.
        .route(
            rest::SETTINGS_PATH,
            get(settings).put(update_settings).fallback(not_found),
        )
        .route(
            rest::INVITES_PATH,
            get(invites).post(create_invite).fallback(not_found),
        )
        .route(
            "/api/admin/invites/{invite}",
            delete(cancel_invite).fallback(not_found),
        )
        .merge(authenticated)
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit));

    let origins: Vec<HeaderValue> = state
        .config
        .cors_origins
        .iter()
        .filter_map(|origin| origin.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route(rest::HEALTH_PATH, get(health))
        .route(protocol::ws::PATH, get(ws::upgrade))
        .merge(api)
        .fallback(not_found)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// A [`ServiceError`] as an HTTP response with an [`ApiError`] body.
struct Failure(ServiceError);

impl From<ServiceError> for Failure {
    fn from(error: ServiceError) -> Self {
        Self(error)
    }
}

fn error_response(status: StatusCode, code: ErrorCode, message: String) -> Response {
    (status, Json(ApiError { code, message })).into_response()
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            ServiceError::Unauthorized | ServiceError::InvalidCredentials => {
                StatusCode::UNAUTHORIZED
            }
            ServiceError::BadRequest
            | ServiceError::InvalidEmail
            | ServiceError::WeakPassword
            | ServiceError::InvalidHandle
            | ServiceError::InvalidName
            | ServiceError::NoteTooLong
            | ServiceError::InvalidContactName
            | ServiceError::InvalidContactEmail
            | ServiceError::InvalidContactPhone
            | ServiceError::ContactFieldTooLong
            | ServiceError::NoteEmpty
            | ServiceError::NoteTextTooLong
            | ServiceError::InvalidDueDay
            | ServiceError::InvalidInterval
            | ServiceError::Store(StoreError::NotRecurring)
            | ServiceError::InvalidColor
            | ServiceError::InvalidBirthday
            | ServiceError::BirthdayInFuture
            | ServiceError::InvalidSetting
            | ServiceError::NotAnImage
            | ServiceError::EmptyMessage
            | ServiceError::MessageTooLong => StatusCode::BAD_REQUEST,
            ServiceError::RegistrationClosed
            | ServiceError::Store(StoreError::RegistrationClosed) => StatusCode::FORBIDDEN,
            ServiceError::EmailTaken
            | ServiceError::Store(StoreError::EmailTaken | StoreError::HandleTaken) => {
                StatusCode::CONFLICT
            }
            ServiceError::PictureTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ServiceError::NotFound
            | ServiceError::Store(
                StoreError::NoSuchInvite
                | StoreError::NoSuchHousehold
                | StoreError::NoSuchMember
                | StoreError::NoSuchTask
                | StoreError::NoSuchContact
                | StoreError::NoSuchNote
                | StoreError::NoSuchEntry
                | StoreError::Invite(InviteProblem::Unknown),
            ) => StatusCode::NOT_FOUND,
            ServiceError::Store(StoreError::NotOwner) => StatusCode::FORBIDDEN,
            ServiceError::Store(StoreError::InvalidAssignee) => StatusCode::BAD_REQUEST,
            ServiceError::Store(StoreError::OwnerMustStay) => StatusCode::CONFLICT,
            ServiceError::Store(StoreError::Invite(_)) => StatusCode::GONE,
            ServiceError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            ServiceError::Store(StoreError::UnknownChannel) => StatusCode::NOT_FOUND,
            ServiceError::Store(StoreError::Backend(_)) | ServiceError::Internal => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        let message = if status == StatusCode::INTERNAL_SERVER_ERROR {
            // Details go to the log, not to the client.
            tracing::error!(error = %self.0, "request failed");
            "internal error".to_owned()
        } else {
            self.0.to_string()
        };
        error_response(status, self.0.code(), message)
    }
}

/// The address a request came from. Behind reverse proxies every connection
/// comes from the nearest one, so with `proxy_hops` set to the number of
/// proxies in front of the server, the address that many entries from the
/// right of `X-Forwarded-For` is used: each proxy appends the address it saw,
/// and anything further left could be forged by the client.
fn client_ip(state: &AppState, headers: &HeaderMap, peer: SocketAddr) -> IpAddr {
    let hops = state.config.proxy_hops;
    if hops == 0 {
        return peer.ip();
    }
    headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .rev()
        .nth(hops - 1)
        .and_then(|ip| ip.trim().parse().ok())
        .unwrap_or_else(|| peer.ip())
}

async fn rate_limit(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    if !state
        .requests
        .allow(client_ip(&state, request.headers(), peer))
    {
        return Failure(ServiceError::RateLimited).into_response();
    }
    next.run(request).await
}

async fn auth_rate_limit(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    if !state
        .sign_ins
        .allow(client_ip(&state, request.headers(), peer))
    {
        return Failure(ServiceError::RateLimited).into_response();
    }
    next.run(request).await
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
}

/// The session token of an authenticated request.
#[derive(Clone)]
struct Token(String);

/// Requires a valid bearer token and attaches the user to the request.
async fn authenticate(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, Failure> {
    let token = bearer(request.headers())
        .ok_or(ServiceError::Unauthorized)?
        .to_owned();
    let user = state.chat.authenticate(&token).await?;
    request.extensions_mut().insert(user);
    request.extensions_mut().insert(Token(token));
    Ok(next.run(request).await)
}

async fn health(State(state): State<AppState>) -> StatusCode {
    if state.chat.healthy().await {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

/// Why a sign-in or registration failed.
enum SignInFailure {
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
            Self::Service(error) => Failure(error).into_response(),
        }
    }
}

async fn login(
    State(state): State<AppState>,
    request: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, SignInFailure> {
    let Json(request) = request?;
    Ok(Json(
        state.chat.login(&request.email, &request.password).await?,
    ))
}

async fn register(
    State(state): State<AppState>,
    request: Result<Json<RegisterRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, SignInFailure> {
    let Json(request) = request?;
    Ok(Json(
        state
            .chat
            .register(&request.email, &request.password, request.invite.as_deref())
            .await?,
    ))
}

async fn logout(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
) -> Result<StatusCode, Failure> {
    state.chat.logout(&token).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn change_password(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<StatusCode, Failure> {
    state
        .chat
        .change_password(&token, &request.current_password, &request.new_password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ServerSettings>, Failure> {
    Ok(Json(
        state.chat.settings(bearer(&headers).unwrap_or("")).await?,
    ))
}

async fn update_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ServerSettings>, JsonRejection>,
) -> Result<Json<ServerSettings>, Failure> {
    let token = bearer(&headers).unwrap_or("");
    // Who is asking comes first: only the admin learns that a body is wrong.
    state.chat.require_admin(token).await?;
    let Json(settings) = body.map_err(|rejection| {
        tracing::debug!(%rejection, "unreadable settings");
        ServiceError::BadRequest
    })?;
    Ok(Json(state.chat.update_settings(token, settings).await?))
}

async fn check_invite(
    State(state): State<AppState>,
    body: Result<Json<CheckInviteRequest>, JsonRejection>,
) -> Result<StatusCode, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    state.chat.check_invite(&request.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn invites(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<InvitesResponse>, Failure> {
    Ok(Json(
        state.chat.invites(bearer(&headers).unwrap_or("")).await?,
    ))
}

async fn create_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<CreateInviteRequest>, JsonRejection>,
) -> Result<Json<CreatedInvite>, Failure> {
    let token = bearer(&headers).unwrap_or("");
    state.chat.require_admin(token).await?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state.chat.create_invite(token, request.valid_days).await?,
    ))
}

async fn cancel_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    id: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, Failure> {
    let token = bearer(&headers).unwrap_or("");
    // Also for an id that is not a number, so that others learn nothing.
    state.chat.require_admin(token).await?;
    let Path(id) = id.map_err(|_| ServiceError::NotFound)?;
    state.chat.cancel_invite(token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn households(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
) -> Result<Json<HouseholdsResponse>, Failure> {
    Ok(Json(state.chat.households(&token).await?))
}

async fn create_household(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<CreateHouseholdRequest>, JsonRejection>,
) -> Result<Json<Household>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state.chat.create_household(&token, &request.name).await?,
    ))
}

/// The ids of a path. Anything that is not a number names nothing.
fn ids<T>(path: Result<Path<T>, PathRejection>) -> Result<T, ServiceError> {
    path.map(|Path(ids)| ids)
        .map_err(|_| ServiceError::NotFound)
}

async fn read_household(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<HouseholdDetails>, Failure> {
    Ok(Json(state.chat.household(&token, ids(path)?).await?))
}

async fn remove_member(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<(u64, u64)>, PathRejection>,
) -> Result<StatusCode, Failure> {
    let (id, user) = ids(path)?;
    state.chat.remove_member(&token, id, UserId(user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_household_invite(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<CreateInviteRequest>, JsonRejection>,
) -> Result<Json<CreatedInvite>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state
            .chat
            .create_household_invite(&token, id, request.valid_days)
            .await?,
    ))
}

async fn cancel_household_invite(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<(u64, u64)>, PathRejection>,
) -> Result<StatusCode, Failure> {
    let (id, invite) = ids(path)?;
    state
        .chat
        .cancel_household_invite(&token, id, invite)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn preview_household_invite(
    State(state): State<AppState>,
    body: Result<Json<HouseholdInviteRequest>, JsonRejection>,
) -> Result<Json<InvitePreview>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state.chat.preview_household_invite(&request.token).await?,
    ))
}

async fn accept_household_invite(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<HouseholdInviteRequest>, JsonRejection>,
) -> Result<Json<Household>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state
            .chat
            .accept_household_invite(&token, &request.token)
            .await?,
    ))
}

async fn not_found() -> Failure {
    Failure(ServiceError::NotFound)
}

async fn read_profile(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
) -> Result<Json<Profile>, Failure> {
    Ok(Json(state.chat.profile(&token).await?))
}

/// A body that cannot be read is a bad request, not an outdated client.
fn unreadable(rejection: &JsonRejection) -> ServiceError {
    tracing::debug!(status = %rejection.status(), "unreadable request");
    ServiceError::BadRequest
}

async fn update_profile(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<ProfileUpdate>, JsonRejection>,
) -> Result<Json<Profile>, Failure> {
    let Json(change) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.update_profile(&token, change).await?))
}

async fn picture(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
) -> Result<Json<Picture>, Failure> {
    Ok(Json(state.chat.picture(&token).await?))
}

async fn set_picture(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<Picture>, JsonRejection>,
) -> Result<Json<Profile>, Failure> {
    let Json(picture) = body.map_err(|rejection| {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ServiceError::PictureTooLarge
        } else {
            unreadable(&rejection)
        }
    })?;
    Ok(Json(state.chat.set_picture(&token, picture).await?))
}

async fn remove_picture(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
) -> Result<Json<Profile>, Failure> {
    Ok(Json(state.chat.remove_picture(&token).await?))
}

async fn channels(State(state): State<AppState>) -> Result<Json<ChannelsResponse>, Failure> {
    let channels = state.chat.channels().await?;
    Ok(Json(ChannelsResponse { channels }))
}

async fn history(
    State(state): State<AppState>,
    Path(channel): Path<u64>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<HistoryResponse>, Failure> {
    Ok(Json(state.chat.history(ChannelId(channel), query).await?))
}

async fn tasks(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    query: Result<Query<TasksQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<TasksResponse>, Failure> {
    let Query(TasksQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(state.chat.tasks(&token, since).await?))
}

async fn create_task(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<CreateTask>, JsonRejection>,
) -> Result<Json<Task>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.create_task(&token, request).await?))
}

async fn set_task_done(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<SetTaskDone>, JsonRejection>,
) -> Result<Json<Task>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state.chat.set_task_done(&token, id, request.done).await?,
    ))
}

async fn contacts(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    query: Result<Query<ContactsQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<ContactsResponse>, Failure> {
    let Query(ContactsQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(state.chat.contacts(&token, since).await?))
}

async fn create_contact(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<CreateContact>, JsonRejection>,
) -> Result<Json<Contact>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.create_contact(&token, request).await?))
}

async fn update_contact(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateContact>, JsonRejection>,
) -> Result<Json<Contact>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(
        state
            .chat
            .update_contact(&token, id, request.fields)
            .await?,
    ))
}

async fn delete_contact(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Contact>, Failure> {
    let id = ids(path)?;
    Ok(Json(state.chat.delete_contact(&token, id).await?))
}

async fn notes(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    query: Result<Query<NotesQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<NotesResponse>, Failure> {
    let Query(NotesQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(state.chat.notes(&token, since).await?))
}

async fn create_note(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<CreateNote>, JsonRejection>,
) -> Result<Json<Note>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.create_note(&token, request).await?))
}

async fn update_note(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateNote>, JsonRejection>,
) -> Result<Json<Note>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.update_note(&token, id, request).await?))
}

async fn delete_note(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Note>, Failure> {
    let id = ids(path)?;
    Ok(Json(state.chat.delete_note(&token, id).await?))
}

async fn update_task(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateTask>, JsonRejection>,
) -> Result<Json<Task>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.update_task(&token, id, request).await?))
}

async fn check_task(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<CheckTask>, JsonRejection>,
) -> Result<Json<Task>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.check_task(&token, id, request.day).await?))
}

async fn delete_task(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Task>, Failure> {
    let id = ids(path)?;
    Ok(Json(state.chat.delete_task(&token, id).await?))
}

async fn calendar_entries(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    query: Result<Query<CalendarQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<CalendarResponse>, Failure> {
    let Query(CalendarQuery { since }) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(state.chat.calendar(&token, since).await?))
}

async fn create_entry(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    body: Result<Json<CreateEntry>, JsonRejection>,
) -> Result<Json<CalendarEntry>, Failure> {
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.create_entry(&token, request).await?))
}

async fn update_entry(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
    body: Result<Json<UpdateEntry>, JsonRejection>,
) -> Result<Json<CalendarEntry>, Failure> {
    let id = ids(path)?;
    let Json(request) = body.map_err(|rejection| unreadable(&rejection))?;
    Ok(Json(state.chat.update_entry(&token, id, request).await?))
}

async fn delete_entry(
    State(state): State<AppState>,
    axum::Extension(Token(token)): axum::Extension<Token>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<CalendarEntry>, Failure> {
    let id = ids(path)?;
    Ok(Json(state.chat.delete_entry(&token, id).await?))
}
