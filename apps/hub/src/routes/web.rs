//! The pages of the Hub's dashboard. They run with sessions, encrypted cookies
//! and CSRF protection.

use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{account, dashboard};

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::show);
    route.get("/servers", dashboard::servers_page);
    route.put("/servers/{server}/ban", dashboard::ban_server);
    route.post("/servers/{server}/probation", dashboard::end_probation);
    route.get("/players", dashboard::players_page);
    route.get("/events", dashboard::events_page);
    route.post("/events", dashboard::create_event);
    route.get("/raids", dashboard::raids_page);
    route.post("/raids", dashboard::create_raid);
    route.get("/login", account::login_page);
    // Guessing the admin's password takes a long time.
    route
        .post("/login", account::login)
        .middleware(Throttle::per_minute(10));
    route.post("/logout", account::logout);
    route.get("/register", account::register_page);
    route.post("/register", account::register);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
