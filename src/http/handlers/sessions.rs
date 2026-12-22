//! Signing in and out: the session is the resource.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::login_limit::LoginLimit;
use crate::http::sign_in::sign_in;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", ())
}

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = LoginLimit::check(&login.email, login.request()).await?;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        limit.hit().await?;
        invalid!(email => "These credentials do not match our records.");
    };
    limit.clear().await?;

    sign_in(&auth, &session, &user, login.remember).await
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
