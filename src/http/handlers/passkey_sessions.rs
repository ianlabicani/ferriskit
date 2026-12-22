//! Signing in with a passkey instead of a password.

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::features::passkeys::{PasskeyPurpose, StartPasskeySignInAction, VerifyPasskeyAction};
use crate::http::handlers::dashboard;
use crate::http::passkey_session;
use crate::http::resources::PasskeyCeremonyResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct StorePasskeySession {
    #[validate(required, max_length(100))]
    ceremony: String,
    /// The browser's answer, as JSON text.
    #[validate(required, max_length(20_000))]
    credential: String,
}

/// What the page asks the browser for.
pub async fn create() -> laravel::Result<Json<PasskeyCeremonyResource>> {
    let started = StartPasskeySignInAction.handle(PasskeyPurpose::SignIn).await?;

    Ok(Json(started.into()))
}

/// Straight to `Auth::login`, without the code `sign_in` may ask for: a passkey is both factors.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<StorePasskeySession>,
) -> laravel::Result<Redirect> {
    let (user, passkey) = VerifyPasskeyAction
        .handle(PasskeyPurpose::SignIn, &input.ceremony, &input.credential)
        .await?;

    auth.login(&user).await?;
    passkey_session::remember(&session, passkey.id);
    Ok(Redirect::intended(dashboard::show, ()))
}
