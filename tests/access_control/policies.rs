use app::features::access_control::{PermissionPolicy, RolePolicy, SystemPermission};
use laravel::prelude::*;

use crate::support::user_with;

#[laravel::test]
async fn role_abilities_follow_the_permissions_php_maps_them_to(_app: Application) -> laravel::Result<()> {
    let nobody = user_with(&[]).await?;
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;
    let role_assigner = user_with(&[SystemPermission::AssignRoles]).await?;

    for (user, view_any, manage, assign_permissions, assign_to_users) in [
        (&nobody, false, false, false, false),
        (&manager, true, true, false, false),
        (&assigner, true, false, true, false),
        (&role_assigner, false, false, false, true),
    ] {
        assert_eq!(user.can(RolePolicy::view_any, ()).await?, view_any, "{}", user.name);
        assert_eq!(user.can(RolePolicy::create, ()).await?, manage);
        assert_eq!(user.can(RolePolicy::update, ()).await?, manage);
        assert_eq!(user.can(RolePolicy::delete, ()).await?, manage);
        assert_eq!(user.can(RolePolicy::assign_permissions, ()).await?, assign_permissions);
        assert_eq!(user.can(RolePolicy::assign_to_users, ()).await?, assign_to_users);
    }
    Ok(())
}

#[laravel::test]
async fn permission_abilities_follow_managing_permissions(_app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;
    let others = user_with(&[
        SystemPermission::ManageRoles,
        SystemPermission::AssignPermissions,
        SystemPermission::AssignRoles,
    ])
    .await?;

    for (user, allowed) in [(&manager, true), (&others, false)] {
        assert_eq!(user.can(PermissionPolicy::view_any, ()).await?, allowed);
        assert_eq!(user.can(PermissionPolicy::create, ()).await?, allowed);
        assert_eq!(user.can(PermissionPolicy::update, ()).await?, allowed);
        assert_eq!(user.can(PermissionPolicy::delete, ()).await?, allowed);
    }
    Ok(())
}
