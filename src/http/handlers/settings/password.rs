//! The signed-in user's password; see `.ai/rules/features/accounts.md`.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::{ChangePasswordAction, UserPolicy};
use crate::http::props::Toast;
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

    ChangePasswordAction.handle(&actor, &auth, &input.password).await?;

    inertia::flash("toast", Toast::success("Password updated."))?;
    Ok(Redirect::back())
}
