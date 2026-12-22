//! The code a user with two-factor on is asked for after their password.

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;

use crate::features::two_factor::{PassTwoFactorChallengeAction, TwoFactorAnswer};
use crate::http::handlers::sessions;
use crate::http::sign_in::PendingSignIn;
use crate::models::User;

/// One or the other: a code from the app, or a recovery code.
#[laravel::input]
#[validate(anyone)]
pub struct StoreTwoFactorChallenge {
    #[validate(required_without(recovery_code), max_length(6))]
    code: Option<String>,
    #[validate(max_length(50))]
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> Response {
    if PendingSignIn::of(&session).is_none() {
        return redirect!(sessions::create).into_response();
    }
    inertia::render("Auth/TwoFactorChallenge", ()).into_response()
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<StoreTwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(pending) = PendingSignIn::of(&session) else {
        return Ok(log_in_again("That took too long. Please log in again."));
    };
    let answer = TwoFactorAnswer::from_fields(input.code, input.recovery_code);

    let Some(user) = PassTwoFactorChallengeAction.handle(&pending.proven, &answer).await? else {
        return Ok(log_in_again("Your password was changed. Please log in again."));
    };

    pending.finish(&auth, &session, &user).await
}

fn log_in_again(status: &str) -> Redirect {
    redirect!(sessions::create).with("status", status)
}
