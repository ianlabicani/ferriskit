//! The signed-in user's two-factor: starting it, confirming it with a code, and turning it off.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::two_factor::{
    AuthenticatorQuery, ConfirmTwoFactorAction, StartTwoFactorAction, TurnOffTwoFactorAction,
};
use crate::http::props::{NewRecoveryCodes, Toast, TwoFactorEditProps, TwoFactorSetup};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTwoFactor {
    #[validate(required, digits(6))]
    code: String,
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(actor: Actor) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(UserPolicy::update, user).await?;

    let authenticator = AuthenticatorQuery.handle(user).await?;

    let waiting = authenticator.as_ref().filter(|authenticator| !authenticator.is_on());
    let setup = waiting
        .map(|authenticator| TwoFactorSetup::new(&laravel::config().app.name, &user.email, &authenticator.secret))
        .transpose()?;
    let props = TwoFactorEditProps {
        enabled: authenticator
            .as_ref()
            .is_some_and(|authenticator| authenticator.is_on()),
        recovery_codes_left: authenticator
            .as_ref()
            .map_or(0, |authenticator| authenticator.recovery_codes_left()),
        setup,
    };
    // The browser keeps a page's props in its history, where the setup key would outlive the page.
    Ok(inertia::render("Settings/TwoFactor", props).encrypt_history(true))
}

pub async fn store(actor: Actor) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    StartTwoFactorAction.handle(&actor).await?;

    Ok(Redirect::back())
}

pub async fn update(actor: Actor, auth: Auth<User>, Valid(input): Valid<UpdateTwoFactor>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let codes = ConfirmTwoFactorAction.handle(&actor, &input.code).await?;
    // Setting the same password again signs out every other browser (`authentication.md`, "Logging out
    // other devices"), which the password alone had let in.
    auth.update_password(&input.password).await?;

    inertia::flash("newRecoveryCodes", NewRecoveryCodes { codes })?;
    inertia::flash("toast", Toast::success("Two-factor authentication is on."))?;
    Ok(Redirect::back())
}

pub async fn destroy(actor: Actor) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    TurnOffTwoFactorAction.handle(&actor).await?;

    inertia::flash("toast", Toast::success("Two-factor authentication is off."))?;
    Ok(Redirect::back())
}
