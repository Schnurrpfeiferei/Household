//! Configures the application: migrations, the Hub's service, sign-in, routes
//! and middleware.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::Hub;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::services::{HubService, HubSettings};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.singleton(async |app| {
                let hub = app.config().section::<Hub>();
                Ok(HubService::new(HubSettings {
                    allow_http: hub.allow_http,
                    probation_days: hub.probation_days,
                }))
            });
        })
        .with_ticks(|ticks, _| {
            // Closes the weeks of the household leagues (#284).
            ticks
                .every(1.hours(), close_weeks)
                .name("close-weeks")
                .when(|host| host.is_server());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

async fn close_weeks(hub: Inject<HubService>) -> laravel::Result<()> {
    hub.hub_close_weeks()
        .await
        .map(drop)
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

pub fn create() -> Application {
    configure().create()
}
