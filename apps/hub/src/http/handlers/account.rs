//! Signing up, in and out (#298). The first account that signs up is the
//! Hub's admin; after that sign-up is closed, so nobody else can become one.

use laravel::auth::Auth;
use laravel::axum::extract::Json;
use laravel::hash::Password;
use laravel::http::{Redirect, Response};
use laravel::inertia::{self, props};
use laravel::model::create;
use serde::Deserialize;

use crate::models::User;

/// Fewest and most characters of a password. Bcrypt reads 72 bytes at most.
const MIN_PASSWORD_CHARS: usize = 8;
const MAX_PASSWORD_BYTES: usize = 72;

#[derive(Deserialize)]
pub struct Login {
    pub email: String,
    pub password: Password,
}

#[derive(Deserialize)]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: Password,
}

/// Whether an account exists, which closes sign-up.
pub async fn has_admin() -> laravel::Result<bool> {
    Ok(User::query().first().await?.is_some())
}

#[laravel::auth::page(login)]
pub async fn login_page(auth: Auth<User>) -> laravel::Result<Response> {
    if auth.check().await? {
        return Ok(Response::new(Redirect::to("/")));
    }
    if !has_admin().await? {
        return Ok(Response::new(Redirect::to("/register")));
    }
    Ok(Response::new(inertia::render("Hub/Login", props! {})))
}

pub async fn login(auth: Auth<User>, Json(form): Json<Login>) -> laravel::Result<Redirect> {
    let email = form.email.trim().to_lowercase();
    if let Some(user) = auth.validate(&email, &form.password).await? {
        auth.login(&user).await?;
        return Ok(Redirect::to("/"));
    }
    inertia::flash("error", "Wrong email or password.")?;
    Ok(Redirect::back())
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}

pub async fn register_page(auth: Auth<User>) -> laravel::Result<Response> {
    if auth.check().await? {
        return Ok(Response::new(Redirect::to("/")));
    }
    Ok(Response::new(inertia::render(
        "Hub/Register",
        props! { open => !has_admin().await? },
    )))
}

/// What is wrong with a sign-up, in words for the page.
fn problem(form: &SignUp, email: &str) -> Option<&'static str> {
    let valid_email = email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && domain.contains('.') && !email.chars().any(char::is_whitespace)
    });
    if form.name.trim().is_empty() || form.name.chars().count() > 100 {
        Some("Give a name of up to 100 characters.")
    } else if !valid_email || email.len() > 254 {
        Some("That is not an email address.")
    } else if form.password.as_str().chars().count() < MIN_PASSWORD_CHARS
        || form.password.as_str().len() > MAX_PASSWORD_BYTES
    {
        Some("Choose a password of 8 to 72 characters.")
    } else {
        None
    }
}

pub async fn register(auth: Auth<User>, Json(form): Json<SignUp>) -> laravel::Result<Redirect> {
    if has_admin().await? {
        inertia::flash("error", "Sign-up is closed: the Hub has its admin.")?;
        return Ok(Redirect::to("/login"));
    }
    let email = form.email.trim().to_lowercase();
    if let Some(problem) = problem(&form, &email) {
        inertia::flash("error", problem)?;
        return Ok(Redirect::back());
    }
    let user = create!(User {
        name: form.name.trim(),
        email: email.as_str(),
        password: form.password.as_str(),
    })
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::to("/"))
}
