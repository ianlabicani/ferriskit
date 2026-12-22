//! Email verification: the notice, a new link on request, and the signed link itself. The
//! framework's `EmailVerification` writes `email_verified_at`; see `.ai/rules/features/accounts.md`.

use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::inertia;
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::{UserPolicy, VerifyEmailAction};
use crate::http::handlers::dashboard;
use crate::http::props::VerifyEmailProps;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn show(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render("Auth/VerifyEmail", VerifyEmailProps { email: user.email }).into_response()
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "We have sent you a new verification link."))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(actor: Actor, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    VerifyEmailAction.handle(&actor, &verification).await?;

    Ok(Redirect::intended(dashboard::show, ()).with("status", "Your email is verified."))
}
