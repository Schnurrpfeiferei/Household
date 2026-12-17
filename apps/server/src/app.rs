//! Configures the application: migrations, services, routes and middleware.

use crate::protocol::ErrorCode;
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Response, StatusCode};
use laravel::prelude::*;
use laravel::{Application, inertia};

use crate::config::{ApiLimits, Documents, Hub, Imports, Secrets, TrustedProxies, VideoTools};
use crate::http::error::error_response;
use crate::http::handlers::api as handlers;
use crate::http::middleware::HandleInertiaRequests;
use crate::import::video::VideoPrograms;
use crate::routes;
use crate::services::Secret;
use crate::services::{DocumentSettings, HouseholdService, HubSettings, ServiceConfig};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.singleton(async |app| {
                let documents = DocumentSettings::from(app.config().section::<Documents>());
                let key = app.config().section::<Secrets>().key.trim().to_owned();
                let hub = app.config().section::<Hub>();
                let hub = HubSettings {
                    enabled: hub.enabled,
                    default_url: hub.url.trim().trim_end_matches('/').to_owned(),
                    allow_http: hub.allow_http,
                    app_url: app
                        .config()
                        .section::<laravel::config::app::App>()
                        .url
                        .clone(),
                };
                HouseholdService::new(ServiceConfig {
                    documents,
                    secrets_key: (!key.is_empty()).then(|| Secret::new(key)),
                    import_allow_loopback: app.config().section::<Imports>().allow_loopback,
                    video_tools: VideoPrograms::from(app.config().section::<VideoTools>()),
                    hub,
                    ..ServiceConfig::default()
                })
                .await
                .map_err(|error| laravel::Error::msg(error.to_string()))
            });
        })
        .with_ticks(|ticks, _| {
            // Runs the import jobs that are waiting, or that a stop of the
            // server interrupted. Jobs live in Postgres, so none is lost.
            ticks
                .every(3.seconds(), run_imports)
                .name("run-imports")
                .immediately()
                .when(|host| host.is_server());
            // The Hub (#284): instances report who shares their numbers, and
            // a Hub closes the weeks of its leagues.
            ticks
                .every(1.hours(), hub_hourly)
                .name("hub-hourly")
                .when(|host| host.is_server());
        })
        .with_routing(|routing, config| {
            let limits = config.section::<ApiLimits>().clone();
            let documents = config.section::<Documents>().clone();
            routing
                .web(routes::web::routes)
                .api(move |route| routes::api::routes(route, &limits, &documents))
                .routes(|route| {
                    route.get(crate::protocol::rest::HEALTH_PATH, handlers::health);
                    route.get(
                        crate::protocol::hub::WELL_KNOWN_PATH,
                        crate::http::handlers::hub::well_known,
                    );
                })
                .health("/up");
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
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

async fn run_imports(service: Inject<HouseholdService>) -> laravel::Result<()> {
    service
        .run_imports()
        .await
        .map(drop)
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

async fn hub_hourly(service: Inject<HouseholdService>) -> laravel::Result<()> {
    if let Err(error) = service.report_online_stats().await {
        tracing::info!(%error, "could not report this week's numbers to the Hub");
    }
    service
        .hub_close_weeks()
        .await
        .map(drop)
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

pub fn create() -> Application {
    configure().create()
}

/// Errors the framework answers by itself on the API, such as a path that does
/// not exist, get the body every other error has.
fn api_error(response: Response, path: &str) -> Response {
    if !path.starts_with("/api") {
        return response;
    }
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
        StatusCode::PAYLOAD_TOO_LARGE if path == crate::protocol::profile::PICTURE_PATH => (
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
