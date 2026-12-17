//! The Hub's routes (#281): every call goes to one handler, which hands the
//! method, the signature headers and the body as sent to the service. Also
//! the instance's side (#282): the admin's connection and people's opt-in.

use crate::protocol::hub::{
    BanInstance, HEADER_INSTANCE, HEADER_NONCE, HEADER_SIGNATURE, HEADER_TIME, HubInstancesResponse,
};
use laravel::axum::Json;
use laravel::axum::body::Bytes;
use laravel::axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use laravel::axum::extract::{Path, Query};
use laravel::axum::http::HeaderMap;
use laravel::container::Inject;
use laravel::http::{IntoResponse, Response, StatusCode};

use crate::protocol::hub::{
    Arena, Board, Duel, Events, Friends, GlobalEvent, Inbox, Leaderboard, League, NewEvent,
    NewRaid, Raid, RaidHit, RaidView, Raids, Reward, Scope, Season, SharedRecipe,
    SharedRecipeSummary, SharedRecipes, Trade, TradeItem, Visit,
};
use crate::protocol::online::{
    AddFriend, ConnectHub, CopyRecipe, HubConnection, JoinOnline, OfferTradeRequest,
    OnlineResponse, RecipeSearchQuery, ScopeQuery, SendGiftRequest, SetTeam, ShareRecipeRequest,
    TradeMoveRequest,
};
use crate::protocol::recipe::Recipe;

use crate::http::error::ApiFailure;
use crate::http::extract::{Bearer, Maybe};
use crate::services::{HouseholdService, HubCall, ServiceError};

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

pub async fn call(
    chat: Inject<HouseholdService>,
    method: Result<Path<String>, PathRejection>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, ApiFailure> {
    let Path(method) = method.map_err(|_| ServiceError::NotFound)?;
    let call = HubCall {
        method,
        instance: header(&headers, HEADER_INSTANCE),
        time: header(&headers, HEADER_TIME),
        nonce: header(&headers, HEADER_NONCE),
        signature: header(&headers, HEADER_SIGNATURE),
        body: body.to_vec(),
    };
    Ok(Json(chat.hub_call(call).await?))
}

pub async fn instances(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<HubInstancesResponse>, ApiFailure> {
    Ok(Json(chat.hub_instances(&token).await?))
}

pub async fn ban(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    id: Result<Path<u64>, PathRejection>,
    body: Result<Json<BanInstance>, JsonRejection>,
) -> Result<StatusCode, ApiFailure> {
    chat.require_admin(&token).await?;
    let Path(id) = id.map_err(|_| ServiceError::NotFound)?;
    let Json(ban) = body.map_err(|_| ServiceError::BadRequest)?;
    chat.hub_set_ban(&token, id, Some(&ban.reason)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unban(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    id: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, ApiFailure> {
    chat.require_admin(&token).await?;
    let Path(id) = id.map_err(|_| ServiceError::NotFound)?;
    chat.hub_set_ban(&token, id, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn connection(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<HubConnection>, ApiFailure> {
    Ok(Json(chat.hub_connection(&token).await?))
}

pub async fn connect(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    body: Result<Json<ConnectHub>, JsonRejection>,
) -> Result<Json<HubConnection>, ApiFailure> {
    chat.require_admin(&token).await?;
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.connect_hub(&token, request).await?))
}

pub async fn verify(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<HubConnection>, ApiFailure> {
    Ok(Json(chat.verify_hub(&token).await?))
}

pub async fn disconnect(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<HubConnection>, ApiFailure> {
    Ok(Json(chat.disconnect_hub(&token).await?))
}

/// The challenge of the Hub's domain check, as plain text; 404 without one.
pub async fn well_known(chat: Inject<HouseholdService>) -> Response {
    match chat.hub_challenge().await {
        Ok(Some(challenge)) => (
            StatusCode::OK,
            [("content-type", "text/plain; charset=utf-8")],
            challenge,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => ApiFailure(error).into_response(),
    }
}

pub async fn online(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<OnlineResponse>, ApiFailure> {
    Ok(Json(chat.online(&token).await?))
}

pub async fn join_online(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<JoinOnline>, JsonRejection>,
) -> Result<Json<OnlineResponse>, ApiFailure> {
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.join_online(&token, request).await?))
}

pub async fn leave_online(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<OnlineResponse>, ApiFailure> {
    Ok(Json(chat.leave_online(&token).await?))
}

pub async fn set_team(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<SetTeam>, JsonRejection>,
) -> Result<Json<Arena>, ApiFailure> {
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.set_online_team(&token, request).await?))
}

pub async fn arena(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Arena>, ApiFailure> {
    Ok(Json(chat.online_arena(&token).await?))
}

pub async fn fight(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Duel>, ApiFailure> {
    Ok(Json(chat.online_fight(&token).await?))
}

pub async fn duel(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    id: Result<Path<u64>, PathRejection>,
) -> Result<Json<Duel>, ApiFailure> {
    let Path(id) = id.map_err(|_| ServiceError::NotFound)?;
    Ok(Json(chat.online_duel(&token, id).await?))
}

pub async fn leaderboard(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    board: Result<Path<Board>, PathRejection>,
    query: Result<Query<ScopeQuery>, QueryRejection>,
) -> Result<Json<Leaderboard>, ApiFailure> {
    let Path(board) = board.map_err(|_| ServiceError::NotFound)?;
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    let scope = query.scope.unwrap_or(Scope::Global);
    Ok(Json(chat.online_leaderboard(&token, board, scope).await?))
}

pub async fn league(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<League>, ApiFailure> {
    Ok(Json(chat.online_league(&token).await?))
}

pub async fn season(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Season>, ApiFailure> {
    Ok(Json(chat.online_season(&token).await?))
}

pub async fn claim_tier(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    tier: Result<Path<u32>, PathRejection>,
) -> Result<Json<Reward>, ApiFailure> {
    let Path(tier) = tier.map_err(|_| ServiceError::NotFound)?;
    Ok(Json(chat.claim_season_tier(&token, tier).await?))
}

pub async fn friends(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Friends>, ApiFailure> {
    Ok(Json(chat.online_friends(&token).await?))
}

pub async fn add_friend(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<AddFriend>, JsonRejection>,
) -> Result<Json<Friends>, ApiFailure> {
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.add_online_friend(&token, request).await?))
}

fn id(path: Result<Path<u64>, PathRejection>) -> Result<u64, ServiceError> {
    path.map(|Path(id)| id).map_err(|_| ServiceError::NotFound)
}

pub async fn accept_friend(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    friend: Result<Path<u64>, PathRejection>,
) -> Result<Json<Friends>, ApiFailure> {
    Ok(Json(chat.accept_online_friend(&token, id(friend)?).await?))
}

pub async fn remove_friend(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    friend: Result<Path<u64>, PathRejection>,
) -> Result<Json<Friends>, ApiFailure> {
    Ok(Json(chat.remove_online_friend(&token, id(friend)?).await?))
}

pub async fn visit(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    friend: Result<Path<u64>, PathRejection>,
) -> Result<Json<Visit>, ApiFailure> {
    Ok(Json(chat.visit_online_friend(&token, id(friend)?).await?))
}

pub async fn like(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    friend: Result<Path<u64>, PathRejection>,
) -> Result<Json<Visit>, ApiFailure> {
    Ok(Json(chat.like_online_friend(&token, id(friend)?).await?))
}

pub async fn gift(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    friend: Result<Path<u64>, PathRejection>,
    body: Result<Json<SendGiftRequest>, JsonRejection>,
) -> Result<Json<Inbox>, ApiFailure> {
    let friend = id(friend)?;
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(
        chat.gift_online_friend(&token, friend, request).await?,
    ))
}

pub async fn inbox(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Inbox>, ApiFailure> {
    Ok(Json(chat.online_inbox(&token).await?))
}

pub async fn claim_gift(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    gift: Result<Path<u64>, PathRejection>,
) -> Result<Json<TradeItem>, ApiFailure> {
    Ok(Json(chat.claim_online_gift(&token, id(gift)?).await?))
}

pub async fn offer_trade(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<OfferTradeRequest>, JsonRejection>,
) -> Result<Json<Trade>, ApiFailure> {
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.offer_online_trade(&token, request).await?))
}

pub async fn act_trade(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    trade: Result<Path<u64>, PathRejection>,
    body: Result<Json<TradeMoveRequest>, JsonRejection>,
) -> Result<Json<Trade>, ApiFailure> {
    let trade = id(trade)?;
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(
        chat.act_online_trade(&token, trade, request.action).await?,
    ))
}

pub async fn claim_trade(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    trade: Result<Path<u64>, PathRejection>,
) -> Result<Json<TradeItem>, ApiFailure> {
    Ok(Json(chat.claim_online_trade(&token, id(trade)?).await?))
}

// ---- Global events, the ghost raid and the recipe exchange (#286) ----

pub async fn admin_events(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<Events>, ApiFailure> {
    Ok(Json(chat.hub_admin_events(&token).await?))
}

pub async fn create_event(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    body: Result<Json<NewEvent>, JsonRejection>,
) -> Result<Json<GlobalEvent>, ApiFailure> {
    let Json(new) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.hub_create_event(&token, new).await?))
}

pub async fn admin_raids(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
) -> Result<Json<Raids>, ApiFailure> {
    Ok(Json(chat.hub_admin_raids(&token).await?))
}

pub async fn create_raid(
    chat: Inject<HouseholdService>,
    Maybe(token): Maybe,
    body: Result<Json<NewRaid>, JsonRejection>,
) -> Result<Json<Raid>, ApiFailure> {
    let Json(new) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.hub_create_raid(&token, new).await?))
}

pub async fn events(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<Events>, ApiFailure> {
    Ok(Json(chat.online_events(&token).await?))
}

pub async fn claim_event(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    event: Result<Path<u64>, PathRejection>,
) -> Result<Json<Reward>, ApiFailure> {
    Ok(Json(chat.claim_online_event(&token, id(event)?).await?))
}

pub async fn raid(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<RaidView>, ApiFailure> {
    Ok(Json(chat.online_raid(&token).await?))
}

pub async fn attack_raid(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
) -> Result<Json<RaidHit>, ApiFailure> {
    Ok(Json(chat.attack_online_raid(&token).await?))
}

pub async fn claim_raid(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    raid: Result<Path<u64>, PathRejection>,
) -> Result<Json<Reward>, ApiFailure> {
    Ok(Json(chat.claim_online_raid(&token, id(raid)?).await?))
}

pub async fn recipes(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    query: Result<Query<RecipeSearchQuery>, QueryRejection>,
) -> Result<Json<SharedRecipes>, ApiFailure> {
    let Query(query) = query.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.online_recipes(&token, query.search).await?))
}

pub async fn share_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    body: Result<Json<ShareRecipeRequest>, JsonRejection>,
) -> Result<Json<SharedRecipeSummary>, ApiFailure> {
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(chat.share_online_recipe(&token, request).await?))
}

pub async fn shared_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    recipe: Result<Path<u64>, PathRejection>,
) -> Result<Json<SharedRecipe>, ApiFailure> {
    Ok(Json(chat.online_recipe(&token, id(recipe)?).await?))
}

pub async fn copy_recipe(
    chat: Inject<HouseholdService>,
    Bearer(token): Bearer,
    recipe: Result<Path<u64>, PathRejection>,
    body: Result<Json<CopyRecipe>, JsonRejection>,
) -> Result<Json<Recipe>, ApiFailure> {
    let recipe = id(recipe)?;
    let Json(request) = body.map_err(|_| ServiceError::BadRequest)?;
    Ok(Json(
        chat.copy_online_recipe(&token, recipe, request).await?,
    ))
}
