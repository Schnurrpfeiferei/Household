//! The Hub's API, which household servers call (#281). Every call is a `POST`
//! to `/api/hub/{method}`, signed by the instance; the service checks it.

use laravel::prelude::*;

use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.post("/hub/{method}", api::call);
    route.fallback(async || laravel::abort(404));
}
