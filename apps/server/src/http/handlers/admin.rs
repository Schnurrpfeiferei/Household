//! The pages of the server's own frontend (`resources/js/pages`).

use laravel::inertia::{self, Page, props};

/// The page at `/`. The admin settings will move here.
pub async fn home() -> Page {
    inertia::render("Home", props! { version => laravel::VERSION })
}
