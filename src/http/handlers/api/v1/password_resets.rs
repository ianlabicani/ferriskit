//! Forgotten passwords over the API: the same broker, tokens, and email as the web pages
//! (`src/http/handlers/password_resets.rs`), without signing anyone in.

use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::features::accounts::VerifyResetEmailAction;
use crate::http::resources::MessageResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email)]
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

/// The same answer whether or not the email has an account.
pub async fn store(passwords: Passwords<User>, Valid(input): Valid<ForgotPassword>) -> laravel::Result<Response> {
    passwords.send_reset_link(&input.email).await?;

    let message = "If that email has an account, we have sent it a reset link.";
    Ok((StatusCode::ACCEPTED, Json(MessageResource { message })).into_response())
}

pub async fn update(
    passwords: Passwords<User>,
    Valid(input): Valid<ResetPassword>,
) -> laravel::Result<Json<MessageResource>> {
    let user = passwords.reset(&input.email, &input.token, &input.password).await?;

    VerifyResetEmailAction.handle(user).await?;

    Ok(Json(MessageResource {
        message: "Your password has been reset.",
    }))
}
