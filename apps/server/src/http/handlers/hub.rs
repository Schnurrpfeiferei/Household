//! The Hub's routes (#281): every call goes to one handler, which hands the
//! method, the signature headers and the body as sent to the service.

use crate::protocol::hub::{
    BanInstance, HEADER_INSTANCE, HEADER_NONCE, HEADER_SIGNATURE, HEADER_TIME, HubInstancesResponse,
};
use laravel::axum::Json;
use laravel::axum::body::Bytes;
use laravel::axum::extract::Path;
use laravel::axum::extract::rejection::{JsonRejection, PathRejection};
use laravel::axum::http::HeaderMap;
use laravel::container::Inject;
use laravel::http::StatusCode;

use crate::http::error::ApiFailure;
use crate::http::extract::Maybe;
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
