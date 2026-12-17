//! The Hub's one API route (#281): every call goes to one handler, which hands
//! the method, the signature headers and the body as sent to the service.

use laravel::axum::Json;
use laravel::axum::body::Bytes;
use laravel::axum::extract::Path;
use laravel::axum::extract::rejection::PathRejection;
use laravel::axum::http::HeaderMap;
use laravel::container::Inject;

use crate::http::error::ApiFailure;
use crate::protocol::hub::{HEADER_INSTANCE, HEADER_NONCE, HEADER_SIGNATURE, HEADER_TIME};
use crate::services::{HubCall, HubService, ServiceError};

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

pub async fn call(
    hub: Inject<HubService>,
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
    Ok(Json(hub.hub_call(call).await?))
}
