//! Checks that run before the REST handlers.

use crate::http::error::ApiFailure;
use crate::services::{HouseholdService, ServiceError};
use laravel::container::Inject;
use laravel::http::{IntoResponse, Next, Request, Response, middleware};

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
