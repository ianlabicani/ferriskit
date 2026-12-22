use app::features::access_control::{
    AccessControlError, Actor, BootstrapAccessControlAction, CreatePermissionAction, CreateRoleAction,
    DeletePermissionAction, DeleteRoleAction, Permission, Role, SUPER_ADMIN, SyncRolePermissionsAction,
    SyncUserRolesAction, SystemPermission, UpdatePermissionAction, UpdateRoleAction,
};
use app::models::User;
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

fn broken(result: laravel::Result<impl std::fmt::Debug>) -> AccessControlError {
    let error = result.expect_err("the action should be refused");
    error
        .downcast_ref::<AccessControlError>()
        .unwrap_or_else(|| panic!("expected an AccessControlError, got {error:?}"))
        .clone()
}

async fn root() -> laravel::Result<User> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await
}

async fn super_admin() -> laravel::Result<Role> {
    Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await
}

async fn system(permission: SystemPermission) -> laravel::Result<Permission> {
    Permission::query()
        .filter(Permission::name.eq(permission.name()))
        .first_or_fail()
        .await
}

/// A user whose only role grants exactly `permissions`.
async fn actor_with(permissions: &[&Permission]) -> laravel::Result<Actor> {
    let role = Role::factory().create().await?;
    role.permissions().attach(permissions.to_vec()).await?;
    let user = User::factory().create().await?;
    user.roles().attach([&role]).await?;
    Ok(Actor::trusted(user))
}

async fn role_ids(user: &User) -> laravel::Result<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = user.roles().get().await?.iter().map(|role| role.id).collect();
    ids.sort();
    Ok(ids)
}

#[laravel::test]
async fn roles_and_permissions_are_created_renamed_and_deleted(app: Application) -> laravel::Result<()> {
    let role = CreateRoleAction.handle("editor").await?;
    let role = UpdateRoleAction.handle(role, "writer").await?;
    let permission = CreatePermissionAction.handle("publish posts").await?;
    let permission = UpdatePermissionAction.handle(permission, "publish articles").await?;

    assert_eq!(
        (role.name.as_str(), permission.name.as_str()),
        ("writer", "publish articles")
    );
    DeleteRoleAction.handle(role).await?;
    DeletePermissionAction.handle(permission).await?;
    app.assert_database_count("roles", 0).await;
    app.assert_database_count("permissions", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_protected_role_keeps_every_protected_permission(_app: Application) -> laravel::Result<()> {
    let actor = Actor::trusted(root().await?);
    let role = super_admin().await?;
    let extra = Permission::factory().create().await?;

    SyncRolePermissionsAction.handle(&actor, &role, &[extra.id]).await?;

    let mut names: Vec<String> = role.permissions().get().await?.into_iter().map(|p| p.name).collect();
    names.sort();
    let mut expected: Vec<String> = SystemPermission::ALL.iter().map(|p| p.name().to_string()).collect();
    expected.push(extra.name);
    expected.sort();
    assert_eq!(names, expected);
    Ok(())
}

#[laravel::test]
async fn an_unprotected_role_gets_exactly_the_permissions_given(_app: Application) -> laravel::Result<()> {
    let actor = Actor::trusted(root().await?);
    let role = Role::factory().create().await?;
    let [kept, dropped] = [
        Permission::factory().create().await?,
        Permission::factory().create().await?,
    ];
    role.permissions().attach([&kept, &dropped]).await?;

    SyncRolePermissionsAction.handle(&actor, &role, &[kept.id]).await?;

    assert_eq!(
        role.permissions().get().await?.iter().map(|p| p.id).collect::<Vec<_>>(),
        [kept.id]
    );
    Ok(())
}

#[laravel::test]
async fn an_actor_adds_and_removes_only_roles_within_their_permissions(_app: Application) -> laravel::Result<()> {
    root().await?;
    let assign_roles = system(SystemPermission::AssignRoles).await?;
    let manage_roles = system(SystemPermission::ManageRoles).await?;
    let actor = actor_with(&[&assign_roles]).await?;
    let within = Role::factory().create().await?;
    within.permissions().attach([&assign_roles]).await?;
    let beyond = Role::factory().create().await?;
    beyond.permissions().attach([&manage_roles]).await?;
    let user = User::factory().create().await?;

    SyncUserRolesAction.handle(&actor, &user, &[within.id]).await?;
    assert_eq!(role_ids(&user).await?, [within.id]);

    assert_eq!(
        broken(SyncUserRolesAction.handle(&actor, &user, &[within.id, beyond.id]).await),
        AccessControlError::RoleExceedsActorPermissions
    );
    user.roles().attach([&beyond]).await?;
    assert_eq!(
        broken(SyncUserRolesAction.handle(&actor, &user, &[within.id]).await),
        AccessControlError::RoleExceedsActorPermissions
    );
    // Keeping a role the actor could not grant is not a change, so it is allowed.
    SyncUserRolesAction.handle(&actor, &user, &[beyond.id]).await?;
    assert_eq!(role_ids(&user).await?, [beyond.id]);
    Ok(())
}

#[laravel::test]
async fn assign_permissions_holders_may_add_any_role(_app: Application) -> laravel::Result<()> {
    root().await?;
    let actor = actor_with(&[
        &system(SystemPermission::AssignPermissions).await?,
        &system(SystemPermission::AssignRoles).await?,
    ])
    .await?;
    let beyond = Role::factory().create().await?;
    beyond
        .permissions()
        .attach([&system(SystemPermission::ManageRoles).await?])
        .await?;
    let user = User::factory().create().await?;

    SyncUserRolesAction.handle(&actor, &user, &[beyond.id]).await?;

    assert_eq!(role_ids(&user).await?, [beyond.id]);
    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_keeps_the_role(_app: Application) -> laravel::Result<()> {
    let root = root().await?;
    let actor = Actor::trusted(root.clone());

    assert_eq!(
        broken(SyncUserRolesAction.handle(&actor, &root, &[]).await),
        AccessControlError::LastSuperAdminCannotBeRemoved
    );

    let second = User::factory().create().await?;
    SyncUserRolesAction
        .handle(&actor, &second, &[super_admin().await?.id])
        .await?;
    SyncUserRolesAction.handle(&actor, &root, &[]).await?;
    assert_eq!(role_ids(&root).await?, Vec::<Uuid>::new());
    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let root = root().await?;
    let actor = Actor::trusted(root.clone());
    let second = User::factory().create().await?;
    SyncUserRolesAction
        .handle(&actor, &second, &[super_admin().await?.id])
        .await?;
    SyncUserRolesAction.handle(&actor, &root, &[]).await?;

    assert_eq!(
        broken(db::transaction(async |_| second.clone().delete().await).await),
        AccessControlError::LastSuperAdminCannotBeRemoved
    );
    Ok(())
}

#[laravel::test]
async fn an_actor_without_permissions_adds_only_roles_without_permissions(_app: Application) -> laravel::Result<()> {
    root().await?;
    // None but the one that lets them hand out roles at all.
    let actor = actor_with(&[&system(SystemPermission::AssignRoles).await?]).await?;
    let empty = Role::factory().create().await?;
    let granting = Role::factory().create().await?;
    granting
        .permissions()
        .attach([&system(SystemPermission::ManageRoles).await?])
        .await?;
    let user = User::factory().create().await?;

    SyncUserRolesAction.handle(&actor, &user, &[empty.id]).await?;
    assert_eq!(
        broken(
            SyncUserRolesAction
                .handle(&actor, &user, &[empty.id, granting.id])
                .await
        ),
        AccessControlError::RoleExceedsActorPermissions
    );
    Ok(())
}

#[laravel::test]
async fn only_an_actor_who_may_assign_changes_what_others_may_do(_app: Application) -> laravel::Result<()> {
    root().await?;
    let actor = Actor::trusted(User::factory().create().await?);
    let role = Role::factory().create().await?;
    let user = User::factory().create().await?;

    for refused in [
        SyncUserRolesAction.handle(&actor, &user, &[role.id]).await,
        SyncRolePermissionsAction.handle(&actor, &role, &[]).await,
    ] {
        assert_eq!(refused.unwrap_err().to_string(), "This action is unauthorized.");
    }
    assert!(role_ids(&user).await?.is_empty());
    Ok(())
}
