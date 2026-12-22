use app::features::access_control::{
    AssignablePermissionListQuery, AssignableRoleListQuery, Permission, PermissionListQuery, Role, RoleListQuery,
    RoleWithPermissionsQuery, UserRoleListQuery,
};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_role_comes_with_its_permissions(_app: Application) -> laravel::Result<()> {
    let role = create!(Role { name: "editor" }).await?;
    let publish = create!(Permission { name: "publish posts" }).await?;
    create!(Permission { name: "delete posts" }).await?;
    role.permissions().sync([publish.id]).await?;

    let found = RoleWithPermissionsQuery.handle(role.id).await?;

    let granted = found.permissions.try_loaded().expect("loaded");
    assert_eq!(granted.iter().map(|each| each.id).collect::<Vec<_>>(), [publish.id]);
    assert!(RoleWithPermissionsQuery.handle(publish.id).await.is_err());
    Ok(())
}

#[laravel::test]
async fn roles_are_searched_counted_and_paged_by_name(_app: Application) -> laravel::Result<()> {
    let editor = create!(Role { name: "editor" }).await?;
    create!(Role { name: "auditor" }).await?;
    editor
        .permissions()
        .attach([&Permission::factory().create().await?])
        .await?;
    User::factory().create().await?.roles().attach([&editor]).await?;
    Role::factory().count(30).create().await?;

    let page = RoleListQuery.handle(None, None).await?;
    let found = RoleListQuery.handle(Some("editor"), None).await?;

    assert_eq!((page.items().len(), page.total()), (25, 32));
    assert_eq!(page.items()[0].name, "auditor");
    let [role] = found.items() else {
        panic!("expected one role, got {:?}", found.items())
    };
    assert_eq!(
        (role.name.as_str(), role.permissions.count(), role.users.count()),
        ("editor", 1, 1)
    );
    Ok(())
}

#[laravel::test]
async fn permissions_are_searched_and_counted(_app: Application) -> laravel::Result<()> {
    let publish = create!(Permission { name: "publish posts" }).await?;
    create!(Permission { name: "delete posts" }).await?;
    Role::factory().create().await?.permissions().attach([&publish]).await?;

    let found = PermissionListQuery.handle(Some("publish"), None).await?;

    let [permission] = found.items() else {
        panic!("expected one permission, got {:?}", found.items())
    };
    assert_eq!(
        (permission.name.as_str(), permission.roles.count()),
        ("publish posts", 1)
    );
    Ok(())
}

#[laravel::test]
async fn users_are_filtered_by_search_and_role_with_roles_loaded(_app: Application) -> laravel::Result<()> {
    let editor = Role::factory().create().await?;
    let ada = create!(User::factory() { name: "Ada", email: "ada@example.com" }).await?;
    create!(User::factory() { name: "Grace", email: "grace@example.com" }).await?;
    ada.roles().attach([&editor]).await?;

    let by_role = UserRoleListQuery.handle(None, Some(editor.id), None).await?;
    let by_email = UserRoleListQuery.handle(Some("grace@"), None, None).await?;

    let [user] = by_role.users.items() else {
        panic!("expected one user, got {:?}", by_role.users.items())
    };
    assert!(
        by_role.assignable.iter().any(|role| role.id == editor.id),
        "every role is offered"
    );
    assert_eq!(user.name, "Ada");
    assert_eq!(user.roles.try_loaded().map(|roles| roles.len()), Some(1));
    assert_eq!(
        by_email
            .users
            .items()
            .iter()
            .map(|user| user.name.as_str())
            .collect::<Vec<_>>(),
        ["Grace"]
    );
    Ok(())
}

#[laravel::test]
async fn assignable_lists_hold_everything_by_name(_app: Application) -> laravel::Result<()> {
    create!(Role { name: "b" }).await?;
    create!(Role { name: "a" }).await?;
    let y = create!(Permission { name: "y" }).await?;
    create!(Permission { name: "x" }).await?;
    let role = create!(Role { name: "c" }).await?;
    role.permissions().attach([&y]).await?;

    let roles: Vec<String> = AssignableRoleListQuery
        .handle()
        .await?
        .into_iter()
        .map(|role| role.name)
        .collect();
    let role_permissions = AssignablePermissionListQuery.handle(&role).await?;
    let permissions: Vec<String> = role_permissions
        .assignable
        .into_iter()
        .map(|permission| permission.name)
        .collect();
    assert_eq!(role_permissions.granted, [y.id]);

    assert_eq!(
        (roles, permissions),
        (
            vec!["a".to_string(), "b".into(), "c".into()],
            vec!["x".to_string(), "y".into()]
        )
    );
    Ok(())
}
