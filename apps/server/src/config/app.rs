use laravel::config::app::App;
use laravel::config::{self, Env};

/// The framework's `app` section, named Household unless `APP_NAME` says
/// otherwise. `APP_KEY` is needed for the pages (it encrypts their cookies); the
/// API alone does not use it.
#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);
    if env.get::<String>("APP_NAME").is_none() {
        app.name = "Household".to_owned();
    }
    app
}
