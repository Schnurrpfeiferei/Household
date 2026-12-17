//! The dashboard's pages (#300): the overview, the servers that registered,
//! their players, global events and ghost raids. Every handler takes the
//! signed-in admin, so a guest is sent to the sign-in page.

use laravel::auth::Authenticated;
use laravel::axum::extract::rejection::PathRejection;
use laravel::axum::extract::{Json, Path, Query};
use laravel::container::Inject;
use laravel::http::{Redirect, Response};
use laravel::inertia::{self, props};
use serde::Deserialize;

use crate::models::User;
use crate::protocol::hub::{NewEvent, NewRaid};
use crate::services::{HubService, ServiceError};

fn failure(error: ServiceError) -> laravel::Error {
    match error {
        ServiceError::NotFound => laravel::abort(404),
        other => laravel::Error::msg(other.to_string()),
    }
}

/// Shows a refused action on the page it came from.
fn refused(error: ServiceError) -> laravel::Result<Redirect> {
    match error {
        ServiceError::NotFound => Err(laravel::abort(404)),
        other => {
            inertia::flash("error", other.to_string())?;
            Ok(Redirect::back())
        }
    }
}

fn done(result: Result<impl Sized, ServiceError>) -> laravel::Result<Redirect> {
    match result {
        Ok(_) => Ok(Redirect::back()),
        Err(error) => refused(error),
    }
}

fn id(path: Result<Path<u64>, PathRejection>) -> laravel::Result<u64> {
    path.map(|Path(id)| id).map_err(|_| laravel::abort(404))
}

#[derive(Deserialize)]
pub struct Range {
    #[serde(default)]
    pub days: Option<u32>,
}

#[laravel::auth::page(home)]
pub async fn show(
    admin: Authenticated<User>,
    hub: Inject<HubService>,
    Query(range): Query<Range>,
) -> laravel::Result<Response> {
    let overview = hub
        .hub_overview(range.days.unwrap_or(30))
        .await
        .map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Hub/Dashboard",
        props! { admin => admin.0.name.clone(), overview },
    )))
}

pub async fn servers_page(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
) -> laravel::Result<Response> {
    let servers = hub.hub_instances().await.map_err(failure)?.instances;
    Ok(Response::new(inertia::render(
        "Hub/Servers",
        props! { servers },
    )))
}

#[derive(Deserialize)]
pub struct ServerBan {
    /// A reason bans; none lifts the ban.
    #[serde(default)]
    pub reason: Option<String>,
}

pub async fn ban_server(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
    path: Result<Path<u64>, PathRejection>,
    Json(form): Json<ServerBan>,
) -> laravel::Result<Redirect> {
    let id = id(path)?;
    done(hub.hub_set_ban(id, form.reason.as_deref()).await)
}

pub async fn end_probation(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
    path: Result<Path<u64>, PathRejection>,
) -> laravel::Result<Redirect> {
    let id = id(path)?;
    done(hub.hub_end_probation(id).await)
}

#[derive(Deserialize)]
pub struct PlayerQuery {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub page: Option<u32>,
}

pub async fn players_page(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
    Query(query): Query<PlayerQuery>,
) -> laravel::Result<Response> {
    let players = hub
        .hub_players(&query.search, query.page.unwrap_or(1))
        .await
        .map_err(failure)?;
    Ok(Response::new(inertia::render(
        "Hub/Players",
        props! { players, search => query.search },
    )))
}

/// What events and raids can name, from the catalogs.
fn catalog() -> serde_json::Value {
    serde_json::json!({
        "species": crate::quests::CATALOG.creatures.iter().map(|c| c.key).collect::<Vec<_>>(),
        "chests": crate::quests::CATALOG.chests.iter().map(|c| c.key).collect::<Vec<_>>(),
        "pieces": crate::house::PIECES.iter().map(|p| p.key).collect::<Vec<_>>(),
    })
}

pub async fn events_page(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
) -> laravel::Result<Response> {
    let events = hub.hub_admin_events().await.map_err(failure)?.events;
    Ok(Response::new(inertia::render(
        "Hub/Events",
        props! { events, catalog => catalog() },
    )))
}

pub async fn create_event(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
    Json(form): Json<NewEvent>,
) -> laravel::Result<Redirect> {
    done(hub.hub_create_event(form).await)
}

pub async fn raids_page(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
) -> laravel::Result<Response> {
    let raids = hub.hub_admin_raids().await.map_err(failure)?.raids;
    Ok(Response::new(inertia::render(
        "Hub/Raids",
        props! { raids, catalog => catalog() },
    )))
}

pub async fn create_raid(
    _admin: Authenticated<User>,
    hub: Inject<HubService>,
    Json(form): Json<NewRaid>,
) -> laravel::Result<Redirect> {
    done(hub.hub_create_raid(form).await)
}
