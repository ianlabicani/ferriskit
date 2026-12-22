//! The page that asks for the password again. `require_password_confirmation` sends users here.

use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::passkeys::PasskeyListQuery;
use crate::http::handlers::settings::two_factor;
use crate::http::password_confirmation;
use crate::http::props::ConfirmPasswordProps;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn create(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let passkeys = PasskeyListQuery.handle(&actor).await?;

    Ok(inertia::render(
        "Auth/ConfirmPassword",
        ConfirmPasswordProps {
            has_passkeys: !passkeys.is_empty(),
        },
    ))
}

pub async fn store(actor: Actor, session: Session, Valid(_input): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    password_confirmation::remember(&session, actor.user());

    Ok(Redirect::intended(two_factor::edit, ()))
}
