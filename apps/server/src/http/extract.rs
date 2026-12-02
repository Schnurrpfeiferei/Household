//! The session token a request carries.

use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::request::Parts;
use laravel::axum::http::{HeaderMap, header};

use laravel::axum::response::Response as AxumResponse;
use laravel::http::IntoResponse;

use super::error::ApiFailure;
use crate::services::ServiceError;

/// The token in `Authorization: Bearer <token>`.
pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
}

/// A request's session token. A request without one is refused as
/// unauthorized before the handler runs.
pub struct Bearer(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Bearer {
    type Rejection = AxumResponse;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        bearer(&parts.headers)
            .map(|token| Self(token.to_owned()))
            .ok_or_else(|| {
                ApiFailure(ServiceError::Unauthorized)
                    .into_response()
                    .into_http()
            })
    }
}

/// The token if there is one, else an empty string, which no session has. For
/// the admin routes, where who is asking decides the answer, not whether they
/// sent a token.
pub struct Maybe(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Maybe {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(bearer(&parts.headers).unwrap_or("").to_owned()))
    }
}
