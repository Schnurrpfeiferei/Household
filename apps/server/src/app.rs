//! Configures the application: migrations, services, routes and middleware.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Response, StatusCode};
use protocol::ErrorCode;

use crate::config::{ApiLimits, TrustedProxies};
use crate::http::error::error_response;
use crate::routes;
use crate::services::{HouseholdService, ServiceConfig};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_services(|app| {
            app.singleton(async |_app| {
                HouseholdService::new(ServiceConfig::default())
                    .await
                    .map_err(|error| laravel::Error::msg(error.to_string()))
            });
        })
        .with_routing(|routing, config| {
            let limits = config.section::<ApiLimits>().clone();
            routing.api_prefix("");
            routing.routes(|route| {
                route.get(protocol::rest::HEALTH_PATH, crate::http::handlers::health);
            });
            routing.api(move |route| routes::api::routes(route, &limits));
        })
        .with_errors(|errors, _| {
            errors.respond(|response, _error, request| api_error(response, request.path()));
        })
        .with_middleware(|middleware, config| {
            let limits = config.section::<ApiLimits>().clone();
            let proxies = config.section::<TrustedProxies>().list.clone();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies.iter().map(String::as_str));
            }
            middleware.api(|api| {
                api.prepend(laravel::http::middleware::Throttle::per_minute(
                    limits.requests_per_minute,
                ));
            });
        })
}

/// Errors the framework answers by itself, such as a path that does not exist,
/// get the body every other error has.
fn api_error(response: Response, path: &str) -> Response {
    let (status, code, message) = match response.status() {
        StatusCode::NOT_FOUND => (StatusCode::NOT_FOUND, ErrorCode::NotFound, "not found"),
        // The admin paths do not admit to existing, whatever the method.
        StatusCode::METHOD_NOT_ALLOWED if path.starts_with("/api/admin") => {
            (StatusCode::NOT_FOUND, ErrorCode::NotFound, "not found")
        }
        StatusCode::METHOD_NOT_ALLOWED => (
            StatusCode::METHOD_NOT_ALLOWED,
            ErrorCode::BadRequest,
            "that method is not allowed here",
        ),
        StatusCode::PAYLOAD_TOO_LARGE if path == protocol::profile::PICTURE_PATH => (
            StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::PictureTooLarge,
            "the picture is too large",
        ),
        StatusCode::PAYLOAD_TOO_LARGE => (
            StatusCode::BAD_REQUEST,
            ErrorCode::BadRequest,
            "the request could not be read",
        ),
        StatusCode::TOO_MANY_REQUESTS => (
            StatusCode::TOO_MANY_REQUESTS,
            ErrorCode::RateLimited,
            "too many requests, slow down",
        ),
        _ => return response,
    };
    error_response(status, code, message.to_owned())
}
