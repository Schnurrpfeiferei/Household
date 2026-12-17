//! The pages of the server's own frontend: the admin dashboard (#134).
//!
//! The admin signs in on `/admin/login` with the normal account password. The
//! session cookie then holds the account's session token, which every page and
//! every action checks again through [`HouseholdService::require_admin`]. Whoever
//! is not the admin gets the page for a path that does not exist, except on the
//! sign-in page, which everyone may open.

use laravel::axum::extract::{Json, Path, Query};
use laravel::http::{Redirect, Response};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::session::Session;
use serde::Deserialize;

use crate::protocol::ai::AiJobSettings;
use crate::protocol::hub::{NewEvent, NewRaid};
use crate::protocol::online::ConnectHub;
use crate::protocol::rest::{RegistrationMode, ServerSettings};
use crate::protocol::secret::SecretChange;
use crate::repositories::admin::ListQuery;
use crate::services::{HouseholdService, ServiceError};

const TOKEN: &str = "admin_token";
const LOGIN: &str = "/admin/login";

fn missing() -> laravel::Error {
    laravel::abort(404)
}

/// The signed-in admin's session token, or the page for a missing path.
async fn admin(session: &Session, chat: &HouseholdService) -> laravel::Result<String> {
    let token: String = session.get(TOKEN).unwrap_or_default();
    chat.require_admin(&token).await.map_err(|_| missing())?;
    Ok(token)
}

/// Like [`admin`] for a page: someone who is not signed in as the admin is sent
/// to the sign-in page.
async fn page_guard(
    session: &Session,
    chat: &HouseholdService,
) -> laravel::Result<Result<String, Response>> {
    let token: String = session.get(TOKEN).unwrap_or_default();
    Ok(match chat.require_admin(&token).await {
        Ok(()) => Ok(token),
        Err(ServiceError::NotFound) => Err(Response::new(Redirect::to(LOGIN))),
        Err(error) => return Err(laravel::Error::msg(error.to_string())),
    })
}

fn failure(error: ServiceError) -> laravel::Error {
    match error {
        ServiceError::NotFound | ServiceError::Unauthorized => missing(),
        other => laravel::Error::msg(other.to_string()),
    }
}

/// Shows a refused action on the page it came from.
fn refused(error: ServiceError) -> laravel::Result<Redirect> {
    match error {
        ServiceError::NotFound | ServiceError::Unauthorized => Err(missing()),
        other => {
            inertia::flash("error", other.to_string())?;
            Ok(Redirect::back())
        }
    }
}

macro_rules! guard {
    ($session:expr, $chat:expr) => {
        match page_guard(&$session, &$chat).await? {
            Ok(token) => token,
            Err(redirect) => return Ok(redirect),
        }
    };
}

#[derive(Deserialize)]
pub struct Login {
    pub email: String,
    pub password: String,
}

pub async fn login_page(
    session: Session,
    chat: Inject<HouseholdService>,
) -> laravel::Result<Response> {
    if page_guard(&session, &chat).await?.is_ok() {
        return Ok(Response::new(Redirect::to("/admin")));
    }
    Ok(Response::new(inertia::render("Admin/Login", props! {})))
}

pub async fn login(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<Login>,
) -> laravel::Result<Redirect> {
    match chat.admin_login(&form.email, &form.password).await {
        Ok(login) => {
            session.regenerate()?;
            session.put(TOKEN, login.token);
            Ok(Redirect::to("/admin"))
        }
        Err(ServiceError::RateLimited) => {
            inertia::flash("error", "Too many attempts. Wait a moment and try again.")?;
            Ok(Redirect::back())
        }
        Err(_) => {
            // One answer for a wrong password, an unknown email, a ban and an
            // account that is not the admin.
            inertia::flash("error", "Wrong email or password.")?;
            Ok(Redirect::back())
        }
    }
}

pub async fn logout(session: Session, chat: Inject<HouseholdService>) -> laravel::Result<Redirect> {
    if let Some(token) = session.get::<String>(TOKEN) {
        chat.logout(&token).await.map_err(failure)?;
    }
    session.invalidate()?;
    Ok(Redirect::to(LOGIN))
}

#[derive(Deserialize, Default)]
pub struct Days {
    #[serde(default)]
    pub days: Option<u32>,
}

pub async fn dashboard(
    session: Session,
    chat: Inject<HouseholdService>,
    Query(query): Query<Days>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let overview = chat
        .admin_overview(&token, query.days.unwrap_or(30))
        .await
        .map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Admin/Dashboard",
        props! { overview },
    )))
}

pub async fn settings_page(
    session: Session,
    chat: Inject<HouseholdService>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let settings = chat.settings(&token).await.map_err(failure)?;
    let invites = chat.invites(&token).await.map_err(failure)?.invites;
    let ai = chat.ai_settings(&token).await.map_err(failure)?;
    let secrets = chat.secrets(&token).await.map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Admin/Settings",
        props! { settings, invites, ai, secrets },
    )))
}

#[derive(Deserialize, Default)]
pub struct Listing {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
}

impl From<Listing> for ListQuery {
    fn from(listing: Listing) -> Self {
        Self {
            search: listing.search.unwrap_or_default(),
            page: listing.page.unwrap_or(1),
        }
    }
}

pub async fn users_page(
    session: Session,
    chat: Inject<HouseholdService>,
    Query(listing): Query<Listing>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let search = listing.search.clone().unwrap_or_default();
    let users = chat
        .admin_users(&token, listing.into())
        .await
        .map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Admin/Users",
        props! { users, search },
    )))
}

pub async fn households_page(
    session: Session,
    chat: Inject<HouseholdService>,
    Query(listing): Query<Listing>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let search = listing.search.clone().unwrap_or_default();
    let households = chat
        .admin_households(&token, listing.into())
        .await
        .map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Admin/Households",
        props! { households, search },
    )))
}

pub async fn household_page(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let Path(id) = id.map_err(|_| missing())?;
    let detail = chat.admin_household(&token, id).await.map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Admin/Household",
        props! { detail },
    )))
}

// Actions. Each checks who is asking first, so that only the admin learns
// that a body is wrong, and a refusal comes back as a message on the page.

#[derive(Deserialize)]
pub struct Registration {
    pub registration: RegistrationMode,
}

pub async fn update_registration(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<Registration>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat
        .update_settings(
            &token,
            ServerSettings {
                registration: form.registration,
            },
        )
        .await
    {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

#[derive(Deserialize)]
pub struct NewInvite {
    #[serde(default)]
    pub valid_days: Option<u32>,
}

pub async fn create_invite(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<NewInvite>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.create_invite(&token, form.valid_days).await {
        Ok(created) => {
            // Shown once: the server keeps only a hash of it.
            inertia::flash("invite_token", created.token)?;
            Ok(Redirect::back())
        }
        Err(error) => refused(error),
    }
}

pub async fn cancel_invite(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(id) = id.map_err(|_| missing())?;
    match chat.cancel_invite(&token, id).await {
        Ok(()) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn update_ai(
    session: Session,
    chat: Inject<HouseholdService>,
    job: Result<Path<String>, laravel::axum::extract::rejection::PathRejection>,
    Json(settings): Json<AiJobSettings>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(job) = job.map_err(|_| missing())?;
    match chat.update_ai_job(&token, &job, settings).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn change_secret(
    session: Session,
    chat: Inject<HouseholdService>,
    name: Result<Path<String>, laravel::axum::extract::rejection::PathRejection>,
    Json(change): Json<SecretChange>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(name) = name.map_err(|_| missing())?;
    match chat.change_secret(&token, &name, change).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

#[derive(Deserialize)]
pub struct Ban {
    pub banned: bool,
}

pub async fn ban_user(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
    Json(form): Json<Ban>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(id) = id.map_err(|_| missing())?;
    match chat.admin_set_banned(&token, id, form.banned).await {
        Ok(()) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

#[derive(Deserialize)]
pub struct Confirm {
    /// The name typed to confirm a deletion.
    pub confirm: String,
}

pub async fn delete_user(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
    Json(form): Json<Confirm>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(id) = id.map_err(|_| missing())?;
    // The typed name has to be the account's public name.
    let users = chat
        .admin_users(
            &token,
            ListQuery {
                search: form.confirm.clone(),
                page: 1,
            },
        )
        .await
        .map_err(failure)?;
    if !users
        .users
        .iter()
        .any(|u| u.id == id && u.name == form.confirm)
    {
        inertia::flash("error", "The name did not match, nothing was deleted.")?;
        return Ok(Redirect::back());
    }
    match chat.admin_delete_user(&token, id).await {
        Ok(()) => Ok(Redirect::to("/admin/users")),
        Err(error) => refused(error),
    }
}

pub async fn delete_household(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
    Json(form): Json<Confirm>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(id) = id.map_err(|_| missing())?;
    let detail = chat.admin_household(&token, id).await.map_err(failure)?;
    if detail.household.name != form.confirm {
        inertia::flash("error", "The name did not match, nothing was deleted.")?;
        return Ok(Redirect::back());
    }
    match chat.admin_delete_household(&token, id).await {
        Ok(()) => Ok(Redirect::to("/admin/households")),
        Err(error) => refused(error),
    }
}

// ---- Online play through a Hub (#281 to #287) ----

/// The Hub connection and, on a server that is a Hub, its instances, events
/// and raids.
pub async fn online_page(
    session: Session,
    chat: Inject<HouseholdService>,
) -> laravel::Result<Response> {
    let token = guard!(session, chat);
    let connection = chat.hub_connection(&token).await.map_err(failure)?;
    let is_hub = connection.can_be_own_hub;
    let (instances, events, raids) = if is_hub {
        (
            chat.hub_instances(&token).await.map_err(failure)?.instances,
            chat.hub_admin_events(&token).await.map_err(failure)?.events,
            chat.hub_admin_raids(&token).await.map_err(failure)?.raids,
        )
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    let secrets_key = chat.secrets_key_set();
    // What events and raids can name, from the catalogs.
    let catalog = serde_json::json!({
        "species": crate::quests::CATALOG.creatures.iter().map(|c| c.key).collect::<Vec<_>>(),
        "chests": crate::quests::CATALOG.chests.iter().map(|c| c.key).collect::<Vec<_>>(),
        "pieces": crate::house::PIECES.iter().map(|p| p.key).collect::<Vec<_>>(),
    });
    Ok(Response::new(inertia::render(
        "Admin/Online",
        props! { connection, is_hub, instances, events, raids, secrets_key, catalog },
    )))
}

pub async fn connect_online(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<ConnectHub>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.connect_hub(&token, form).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn verify_online(
    session: Session,
    chat: Inject<HouseholdService>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.verify_hub(&token).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn disconnect_online(
    session: Session,
    chat: Inject<HouseholdService>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.disconnect_hub(&token).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

#[derive(Deserialize)]
pub struct InstanceBan {
    /// A reason bans; none lifts the ban.
    #[serde(default)]
    pub reason: Option<String>,
}

pub async fn ban_instance(
    session: Session,
    chat: Inject<HouseholdService>,
    id: Result<Path<u64>, laravel::axum::extract::rejection::PathRejection>,
    Json(form): Json<InstanceBan>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    let Path(id) = id.map_err(|_| missing())?;
    match chat.hub_set_ban(&token, id, form.reason.as_deref()).await {
        Ok(()) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn create_event(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<NewEvent>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.hub_create_event(&token, form).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

pub async fn create_raid(
    session: Session,
    chat: Inject<HouseholdService>,
    Json(form): Json<NewRaid>,
) -> laravel::Result<Redirect> {
    let token = admin(&session, &chat).await?;
    match chat.hub_create_raid(&token, form).await {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

/// The page at `/`.
pub async fn home() -> inertia::Page {
    inertia::render("Home", props! { version => laravel::VERSION })
}
