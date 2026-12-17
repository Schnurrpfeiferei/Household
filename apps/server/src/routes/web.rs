//! The pages of the server's own frontend. They run with sessions, encrypted
//! cookies and CSRF protection.

use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::admin;

pub fn routes(route: &mut Router) {
    route.get("/", admin::home);

    route.get("/admin", admin::dashboard);
    route.get("/admin/login", admin::login_page);
    route.post("/admin/login", admin::login);
    route.post("/admin/logout", admin::logout);
    route.get("/admin/settings", admin::settings_page);
    route.put("/admin/settings/registration", admin::update_registration);
    route.post("/admin/invites", admin::create_invite);
    route.delete("/admin/invites/{invite}", admin::cancel_invite);
    route.put("/admin/ai/{job}", admin::update_ai);
    route.put("/admin/secrets/{name}", admin::change_secret);
    route.get("/admin/online", admin::online_page);
    route.put("/admin/online", admin::connect_online);
    route.post("/admin/online/verify", admin::verify_online);
    route.delete("/admin/online", admin::disconnect_online);
    route.put(
        "/admin/online/instances/{instance}/ban",
        admin::ban_instance,
    );
    route.post("/admin/online/events", admin::create_event);
    route.post("/admin/online/raids", admin::create_raid);
    route.get("/admin/users", admin::users_page);
    route.put("/admin/users/{user}/ban", admin::ban_user);
    route.delete("/admin/users/{user}", admin::delete_user);
    route.get("/admin/households", admin::households_page);
    route.get("/admin/households/{household}", admin::household_page);
    route.delete("/admin/households/{household}", admin::delete_household);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
