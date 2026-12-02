use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};

/// Browser origins that may call the API from another origin, such as the web
/// app served on its own address, come from `CORS_ORIGINS`, separated by commas.
#[config::section]
fn cors(env: &Env) -> Cors {
    let listed: String = env.get("CORS_ORIGINS").unwrap_or_default();
    let mut origins: Vec<String> = listed
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect();
    if origins.is_empty() {
        // The Vite development server.
        origins.push("http://localhost:5173".to_owned());
    }
    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::only(["GET", "POST", "PUT", "DELETE"]),
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::only(["authorization", "content-type"]),
        exposed_headers: Vec::new(),
        max_age: None,
        credentials: false,
    }
}
