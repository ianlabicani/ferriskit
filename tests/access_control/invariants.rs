//! Rules about one model's own state, enforced by hooks for every caller.

use app::features::access_control::{
    AccessControlError, BootstrapAccessControlAction, Permission, Role, SUPER_ADMIN, SystemPermission,
};
use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn broken(result: laravel::Result<impl std::fmt::Debug>) -> AccessControlError {
    let error = result.expect_err("the write should be refused");
    error
        .downcast_ref::<AccessControlError>()
        .unwrap_or_else(|| panic!("expected an AccessControlError, got {error:?}"))
        .clone()
}

#[laravel::test]
async fn only_the_bootstrap_creates_protected_records(_app: Application) {
    assert_eq!(
        broken(
            create!(Role {
                name: "owner",
                is_protected: true
            })
            .await
        ),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
    assert_eq!(
        broken(
            create!(Permission {
                name: "own everything",
                is_protected: true
            })
            .await
        ),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
    assert_eq!(
        broken(
            create!(User {
                name: "Owner",
                email: "owner@example.com",
                password: "password",
                is_protected: true
            })
            .await
        ),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
}

#[laravel::test]
async fn the_protected_marker_never_changes(_app: Application) -> laravel::Result<()> {
    let mut role = Role::factory().create().await?;
    let mut permission = Permission::factory().create().await?;
    let mut user = User::factory().create().await?;

    assert_eq!(
        broken(update!(role { is_protected: true }).await),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
    assert_eq!(
        broken(update!(permission { is_protected: true }).await),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
    assert_eq!(
        broken(update!(user { is_protected: true }).await),
        AccessControlError::ProtectionMarkerCannotBeChanged
    );
    Ok(())
}

#[laravel::test]
async fn protected_records_cannot_be_renamed_or_deleted(_app: Application) -> laravel::Result<()> {
    let user = BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await?;
    let mut role = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let mut permission = Permission::query()
        .filter(Permission::name.eq(SystemPermission::ManageRoles.name()))
        .first_or_fail()
        .await?;

    assert_eq!(
        broken(update!(role { name: "renamed" }).await),
        AccessControlError::ProtectedRoleCannotBeRenamed
    );
    assert_eq!(
        broken(update!(permission { name: "renamed" }).await),
        AccessControlError::ProtectedPermissionCannotBeRenamed
    );
    assert_eq!(
        broken(role.delete().await),
        AccessControlError::ProtectedRoleCannotBeDeleted
    );
    assert_eq!(
        broken(permission.delete().await),
        AccessControlError::ProtectedPermissionCannotBeDeleted
    );
    assert_eq!(
        broken(user.delete().await),
        AccessControlError::ProtectedAccountCannotBeDeleted
    );
    Ok(())
}

#[laravel::test]
async fn records_in_use_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let role = Role::factory().create().await?;
    let permission = Permission::factory().create().await?;
    role.permissions().attach([&permission]).await?;
    User::factory().create().await?.roles().attach([&role]).await?;

    assert_eq!(broken(role.delete().await), AccessControlError::RoleIsInUse);
    assert_eq!(broken(permission.delete().await), AccessControlError::PermissionIsInUse);
    Ok(())
}

#[laravel::test]
async fn unprotected_records_not_in_use_can_be_renamed_and_deleted(app: Application) -> laravel::Result<()> {
    let mut role = Role::factory().create().await?;
    update!(role { name: "renamed" }).await?;
    role.delete().await?;
    Permission::factory().create().await?.delete().await?;
    User::factory().create().await?.delete().await?;

    app.assert_database_count("roles", 0).await;
    Ok(())
}

/// Checks go by name, so a rename would grant the new name to every role that holds the old one.
#[laravel::test]
async fn a_granted_permission_cannot_be_renamed(_app: Application) -> laravel::Result<()> {
    let mut permission = Permission::factory().create().await?;
    let role = Role::factory().create().await?;
    role.permissions().attach([&permission]).await?;

    assert_eq!(
        broken(update!(permission { name: "export reports" }).await),
        AccessControlError::GrantedPermissionCannotBeRenamed
    );
    Ok(())
}
