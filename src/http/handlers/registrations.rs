//! Signing up. A guest handler: anyone may register, so it calls its Action with no policy, one
//! of the entries in the handler check's allowlist (`.ai/rules/handlers.md`).

use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::accounts::RegisterUserAction;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = RegisterUserAction
        .handle(&form.name, &form.email, &form.password)
        .await?;

    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(redirect!(dashboard::show))
}
