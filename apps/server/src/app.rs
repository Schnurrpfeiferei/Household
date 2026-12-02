//! Configures the application: migrations, services, routes and middleware.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::config::ApiLimits;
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
        .with_middleware(|middleware, config| {
            let limits = config.section::<ApiLimits>().clone();
            middleware.api(|api| {
                api.prepend(laravel::http::middleware::Throttle::per_minute(
                    limits.requests_per_minute,
                ));
            });
        })
}
