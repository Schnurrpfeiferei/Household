//! The dashboard's overview.

use laravel::auth::Authenticated;
use laravel::http::Response;
use laravel::inertia::{self, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(admin: Authenticated<User>) -> laravel::Result<Response> {
    Ok(Response::new(inertia::render(
        "Hub/Dashboard",
        props! { admin => admin.0.name.clone() },
    )))
}
