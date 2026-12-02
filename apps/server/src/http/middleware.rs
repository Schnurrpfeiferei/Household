//! Checks that run before the REST handlers.

use laravel::container::Inject;
use laravel::http::{IntoResponse, Next, Request, Response, StatusCode, middleware};
use protocol::rest::VERSION_HEADER;
use protocol::{ErrorCode, MIN_PROTOCOL_VERSION, PROTOCOL_VERSION};

use super::error::{ApiFailure, error_response};
use crate::services::{HouseholdService, ServiceError};

/// Requires a valid bearer token. Who the user is stays with the handler.
#[middleware]
pub async fn authenticate(
    chat: Inject<HouseholdService>,
    request: Request,
    next: Next,
) -> Response {
    let token = request
        .header("authorization")
        .and_then(|value| value.strip_prefix("Bearer "));
    let Some(token) = token else {
        return ApiFailure(ServiceError::Unauthorized).into_response();
    };
    match chat.authenticate(token).await {
        Ok(_) => next.run(request).await,
        Err(error) => ApiFailure(error).into_response(),
    }
}

/// Turns away a client that says it speaks a protocol version the server does
/// not. A request that does not say passes.
#[middleware]
pub async fn protocol_version(request: Request, next: Next) -> Response {
    let claimed = request
        .header(VERSION_HEADER)
        .map(|value| value.trim().parse::<u32>());
    match claimed {
        Some(Ok(version)) if !(MIN_PROTOCOL_VERSION..=PROTOCOL_VERSION).contains(&version) => {}
        Some(Err(_)) => {}
        _ => return next.run(request).await,
    }
    error_response(
        StatusCode::UPGRADE_REQUIRED,
        ErrorCode::VersionMismatch,
        "this app is too old for this server, please update it".to_owned(),
    )
}
