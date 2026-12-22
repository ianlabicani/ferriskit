use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::http::NoContent;
use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::http::resources::MessageResource;
use crate::models::User;

/// Sends a new link, which opens in the browser.
pub async fn store(actor: Actor, verification: EmailVerification<User>) -> laravel::Result<Response> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    if actor.user().has_verified_email() {
        return Ok(NoContent.into_response());
    }
    verification.send_link(actor.user()).await?;

    let message = "We have sent you a new verification link.";
    Ok((StatusCode::ACCEPTED, Json(MessageResource { message })).into_response())
}
