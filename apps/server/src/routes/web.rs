//! The pages of the server's own frontend. They run with sessions, encrypted
//! cookies and CSRF protection.

use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::admin;

pub fn routes(route: &mut Router) {
    route.get("/", admin::home);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
