//! The roles a user holds: a sub-resource of the user, replaced as one list.

use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::{Actor, Role, RolePolicy, SyncUserRolesAction};
use crate::http::props::Toast;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserRoles {
    #[validate(present, bail, max_items(100), distinct, each(exists(Role::id)))]
    roles: Vec<Uuid>,
}

pub async fn update(actor: Actor, user: User, Valid(input): Valid<UpdateUserRoles>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::assign_to_users, ()).await?;

    SyncUserRolesAction.handle(&actor, &user, &input.roles).await?;

    inertia::flash("toast", Toast::success(format!("Roles saved for {}.", user.name)))?;
    Ok(Redirect::back())
}
