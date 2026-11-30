//! REST routes and their middleware.

use std::net::SocketAddr;

use axum::extract::{ConnectInfo, Path, Query, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use protocol::rest::{
    self, ChannelsResponse, HistoryQuery, HistoryResponse, LoginRequest, LoginResponse,
};
use protocol::{ApiError, ChannelId, ErrorCode};
use server_core::{ServiceError, StoreError};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::{AppState, ws};

pub(crate) fn router(state: AppState) -> Router {
    let authenticated = Router::new()
        .route(rest::CHANNELS_PATH, get(channels))
        .route("/api/channels/{channel}/messages", get(history))
        .route_layer(middleware::from_fn_with_state(state.clone(), authenticate));

    let api = Router::new()
        .route(rest::LOGIN_PATH, post(login))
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
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route(rest::HEALTH_PATH, get(health))
        .route(protocol::ws::PATH, get(ws::upgrade))
        .merge(api)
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
            ServiceError::Unauthorized => StatusCode::UNAUTHORIZED,
            ServiceError::BadUsername
            | ServiceError::EmptyMessage
            | ServiceError::MessageTooLong => StatusCode::BAD_REQUEST,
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

async fn rate_limit(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    if !state.requests.allow(peer.ip()) {
        return Failure(ServiceError::RateLimited).into_response();
    }
    next.run(request).await
}

/// Requires a valid bearer token and attaches the user to the request.
async fn authenticate(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, Failure> {
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(ServiceError::Unauthorized)?;
    let user = state.chat.authenticate(token).await?;
    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

async fn health(State(state): State<AppState>) -> StatusCode {
    if state.chat.healthy().await {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, Failure> {
    Ok(Json(state.chat.login(&request.username).await?))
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
