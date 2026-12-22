//! Confirming who is there with a passkey, in place of the password. See `password_confirmations`.

use laravel::prelude::*;
use laravel::validation::invalid;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::passkeys::{PasskeyPurpose, StartPasskeySignInAction, VerifyPasskeyAction};
use crate::http::handlers::settings::two_factor;
use crate::http::password_confirmation;
use crate::http::resources::PasskeyCeremonyResource;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePasskeyConfirmation {
    #[validate(required, max_length(100))]
    ceremony: String,
    /// The browser's answer, as JSON text.
    #[validate(required, max_length(20_000))]
    credential: String,
}

pub async fn create(actor: Actor) -> laravel::Result<Json<PasskeyCeremonyResource>> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let started = StartPasskeySignInAction
        .handle(PasskeyPurpose::Confirm(actor.user().id))
        .await?;

    Ok(Json(started.into()))
}

pub async fn store(
    actor: Actor,
    session: Session,
    Valid(input): Valid<StorePasskeyConfirmation>,
) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let purpose = PasskeyPurpose::Confirm(actor.user().id);
    let (user, _) = VerifyPasskeyAction
        .handle(purpose, &input.ceremony, &input.credential)
        .await?;

    if user.id != actor.user().id {
        invalid!(passkey => "This passkey belongs to another account.");
    }
    password_confirmation::remember(&session, &user);
    Ok(Redirect::intended(two_factor::edit, ()))
}
