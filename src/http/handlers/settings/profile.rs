//! The signed-in user's own profile: name and email, and closing the account.

use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::{DeleteAccountAction, UpdateProfileAction, UserPolicy};
use crate::http::props::{ProfileAbilities, ProfileEditProps, Toast};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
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
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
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

    let user = UpdateProfileAction.handle(&actor, &input.name, &input.email).await?;

    if user.email != actor.user().email {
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
