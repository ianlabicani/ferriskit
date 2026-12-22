//! The permissions a role grants: a sub-resource of the role, edited as one list.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::{
    Actor, AssignablePermissionListQuery, Permission, Role, RolePolicy, SyncRolePermissionsAction,
};
use crate::http::props::{AssignablePermission, RolePermissionsEditProps, RoleSummary, Toast};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRolePermissions {
    #[validate(present, bail, max_items(200), distinct, each(exists(Permission::id)))]
    permissions: Vec<Uuid>,
}

pub async fn edit(actor: Actor, role: Role) -> laravel::Result<Page> {
    actor.user().authorize(RolePolicy::assign_permissions, ()).await?;

    let role_permissions = AssignablePermissionListQuery.handle(&role).await?;

    Ok(inertia::render(
        "Settings/Roles/Permissions",
        RolePermissionsEditProps {
            role: RoleSummary::from(&role),
            permission_ids: role_permissions.granted,
            permissions: role_permissions
                .assignable
                .iter()
                .map(AssignablePermission::from)
                .collect(),
        },
    ))
}

pub async fn update(actor: Actor, role: Role, Valid(input): Valid<UpdateRolePermissions>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::assign_permissions, ()).await?;

    SyncRolePermissionsAction
        .handle(&actor, &role, &input.permissions)
        .await?;

    inertia::flash("toast", Toast::success("Role permissions saved."))?;
    Ok(Redirect::back())
}
