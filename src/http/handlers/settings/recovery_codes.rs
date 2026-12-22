//! The signed-in user's recovery codes: shown once, when they are made.

use laravel::inertia;
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::two_factor::RegenerateRecoveryCodesAction;
use crate::http::props::NewRecoveryCodes;

pub async fn store(actor: Actor) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let codes = RegenerateRecoveryCodesAction.handle(&actor).await?;

    inertia::flash("newRecoveryCodes", NewRecoveryCodes { codes })?;
    Ok(Redirect::back())
}
