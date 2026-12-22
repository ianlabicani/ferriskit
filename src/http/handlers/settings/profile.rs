//! The signed-in user's own profile: name and email, and closing the account.

use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::features::access_control::Actor;
use crate::features::accounts::{DeleteAccountAction, UpdateProfileAction, UserPolicy};
use crate::http::props::{ProfileAbilities, ProfileEditProps, Toast};
use crate::models::User;

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
    #[validate(current_password)]
    password: Option<Password>,
}

impl UpdateProfile {
    /// A new email can reset the password, so an open browser is not enough to set one.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user: Option<User> = request.user().await?;
        if user.is_some_and(|user| user.email == self.email) {
            return Ok(rules);
        }
        Ok(rules.field("password", [Rule::required()]))
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(actor: Actor) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(UserPolicy::update, user).await?;

    Ok(inertia::render(
        "Settings/Profile",
        ProfileEditProps {
            can: ProfileAbilities {
                delete: user.can(UserPolicy::delete, user).await?,
            },
        },
    ))
}

pub async fn update(
    actor: Actor,
    verification: EmailVerification<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    // The same test that let the password be left out.
    let email = Some(input.email.as_str()).filter(|email| *email != actor.user().email);
    let user = UpdateProfileAction.handle(&actor, &input.name, email).await?;

    if email.is_some() {
        verification.send_link(&user).await?;
    }
    inertia::flash("toast", Toast::success("Profile saved."))?;
    Ok(Redirect::back())
}

/// Deletes first, so a refused deletion leaves the user signed in to read why.
pub async fn destroy(
    actor: Actor,
    auth: Auth<User>,
    inertia: Inertia,
    Valid(_input): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::delete, actor.user()).await?;

    DeleteAccountAction.handle(&actor).await?;

    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
