use laravel::config::app::App;
use laravel::config::{self, Env};

/// The framework's `app` section, named Household Hub unless `APP_NAME` says
/// otherwise. `APP_KEY` encrypts the dashboard's cookies, so it is required.
#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);
    if env.get::<String>("APP_NAME").is_none() {
        app.name = "Household Hub".to_owned();
    }
    app
}
