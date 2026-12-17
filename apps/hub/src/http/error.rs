//! Errors as instances receive them: a status and an [`ApiError`] body with
//! the same codes as the household server's own.

use laravel::axum::Json;
use laravel::http::{IntoResponse, Response, StatusCode};

use crate::protocol::error::ApiError;
use crate::repositories::StoreError;
use crate::services::ServiceError;

/// A [`ServiceError`] as an HTTP response with an [`ApiError`] body.
pub struct ApiFailure(pub ServiceError);

impl From<ServiceError> for ApiFailure {
    fn from(error: ServiceError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            ServiceError::NotFound => StatusCode::NOT_FOUND,
            ServiceError::BadRequest
            | ServiceError::InvalidName
            | ServiceError::InvalidEmail
            | ServiceError::InvalidSetting
            | ServiceError::InvalidRecipe(_)
            | ServiceError::DomainCheckFailed => StatusCode::BAD_REQUEST,
            ServiceError::RateLimited | ServiceError::DailyLimit => StatusCode::TOO_MANY_REQUESTS,
            ServiceError::AlreadyClaimed => StatusCode::CONFLICT,
            ServiceError::BadSignature => StatusCode::UNAUTHORIZED,
            ServiceError::InstanceBanned
            | ServiceError::NotRanked
            | ServiceError::NotOptedIn
            | ServiceError::NotFriends => StatusCode::FORBIDDEN,
            ServiceError::Implausible(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ServiceError::Store(StoreError::Backend(_)) | ServiceError::Internal => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        if status == StatusCode::INTERNAL_SERVER_ERROR {
            tracing::error!(error = %self.0, "a Hub call failed");
        }
        let body = ApiError {
            code: self.0.code(),
            message: if status == StatusCode::INTERNAL_SERVER_ERROR {
                "internal error".to_owned()
            } else {
                self.0.to_string()
            },
        };
        (status, Json(body)).into_response()
    }
}
