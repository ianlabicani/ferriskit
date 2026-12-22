//! The signed-in user's password. `Auth::update_password` owns the write and signs out the user's
//! other devices; see `.ai/rules/features/accounts.md`.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::{EndResetLinkAction, UserPolicy};
use crate::http::props::Toast;
use crate::mail::{SecurityChange, tell};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    Ok(inertia::render("Settings/Password", ()))
}

pub async fn update(actor: Actor, auth: Auth<User>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    // First, so that a link used at this moment cannot replace the new password.
    EndResetLinkAction.handle(&actor).await?;
    auth.update_password(&input.password).await?;
    tell(actor.user(), SecurityChange::PasswordChanged).await?;

    inertia::flash("toast", Toast::success("Password updated."))?;
    Ok(Redirect::back())
}
