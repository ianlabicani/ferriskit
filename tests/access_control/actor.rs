use app::features::access_control::{Actor, BootstrapAccessControlAction, Permission, Role, SystemPermission};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_actor_holds_the_permissions_of_its_roles(_app: Application) -> laravel::Result<()> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await?;
    let assign_roles = Permission::query()
        .filter(Permission::name.eq(SystemPermission::AssignRoles.name()))
        .first_or_fail()
        .await?;
    let role = Role::factory().create().await?;
    role.permissions().attach([&assign_roles]).await?;
    let user = User::factory().create().await?;
    user.roles().attach([&role]).await?;
    let actor = Actor::trusted(user);

    assert!(actor.has_permission(SystemPermission::AssignRoles).await?);
    assert!(!actor.has_permission(SystemPermission::ManageRoles).await?);
    assert_eq!(actor.permissions().await?.len(), 1);
    Ok(())
}

#[laravel::test]
async fn a_user_without_roles_holds_nothing(_app: Application) -> laravel::Result<()> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await?;
    let actor = Actor::trusted(User::factory().create().await?);

    for permission in SystemPermission::ALL {
        assert!(!actor.has_permission(permission).await?);
    }
    Ok(())
}
