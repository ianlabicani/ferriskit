//! The signed-in user's two-factor: starting it, confirming it with a code, and turning it off.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::two_factor::{
    AuthenticatorQuery, ConfirmTwoFactorAction, StartTwoFactorAction, TurnOffTwoFactorAction,
};
use crate::http::passkey_session;
use crate::http::props::{NewRecoveryCodes, Toast, TwoFactorEditProps, TwoFactorSetup};
use crate::models::User;

/// The setup this browser started. One started elsewhere is not shown here: its key may be known to
/// whoever started it.
const SETUP: &str = "two_factor.setup";

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTwoFactor {
    #[validate(required, digits(6))]
    code: String,
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(actor: Actor, session: Session) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(UserPolicy::update, user).await?;

    let authenticator = AuthenticatorQuery.handle(user).await?;

    let started_here = session.get::<Uuid>(SETUP);
    let waiting = authenticator
        .as_ref()
        .filter(|authenticator| !authenticator.is_on() && started_here == Some(authenticator.id));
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

pub async fn store(actor: Actor, session: Session) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let authenticator = StartTwoFactorAction.handle(&actor).await?;
    session.put(SETUP, authenticator.id);

    Ok(Redirect::back())
}

pub async fn update(
    actor: Actor,
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<UpdateTwoFactor>,
) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let codes = ConfirmTwoFactorAction
        .handle(&actor, &auth, session.get(SETUP), &input.code, &input.password)
        .await?;
    session.forget(SETUP);
    // Its passkey went with the others.
    passkey_session::keep(&session);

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
