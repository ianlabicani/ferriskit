//! Forgotten passwords: ask for a link, then set a new password with it. The framework's
//! `Passwords` broker owns the token and the write; see `.ai/rules/features/accounts.md`.

use laravel::auth::{Auth, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::accounts::VerifyResetEmailAction;
use crate::http::props::ResetPasswordProps;
use crate::http::sign_in::sign_in;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email)]
    email: String,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", ())
}

/// The same answer whether or not the email has an account, so the page reveals nothing.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we have sent it a reset link."))
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(_token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("Auth/ResetPassword", ResetPasswordProps { email })
}

pub async fn update(
    passwords: Passwords<User>,
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    let user = passwords.reset(&form.email, &form.token, &form.password).await?;

    let user = VerifyResetEmailAction.handle(user).await?;

    sign_in(&auth, &session, &user, false).await
}
