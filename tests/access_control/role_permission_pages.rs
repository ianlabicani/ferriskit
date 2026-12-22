use app::features::access_control::{Permission, Role, SUPER_ADMIN, SystemPermission};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{root, user_with};

fn url(role: &Role) -> String {
    format!("/settings/roles/{}/permissions", role.id)
}

async fn granted(role: &Role) -> laravel::Result<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = role
        .permissions()
        .get()
        .await?
        .iter()
        .map(|permission| permission.id)
        .collect();
    ids.sort();
    Ok(ids)
}

#[laravel::test]
async fn editing_a_roles_permissions_needs_assign_permissions(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let role = Role::factory().create().await?;

    app.get(url(&role)).acting_as(&manager).await.assert_forbidden();
    app.put(url(&role))
        .acting_as(&manager)
        .json(json!({ "permissions": [] }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_page_shows_what_the_role_grants_and_could(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;
    let role = Role::factory().create().await?;
    let publish = create!(Permission { name: "publish posts" }).await?;
    role.permissions().attach([&publish]).await?;

    app.get(url(&role))
        .acting_as(&assigner)
        .await
        .assert_inertia()
        .component("Settings/Roles/Permissions")
        .equals("role.id", role.id)
        .equals("permissionIds", [publish.id])
        .has_count("permissions", SystemPermission::ALL.len() + 1);
    Ok(())
}

#[laravel::test]
async fn a_roles_permissions_are_replaced(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;
    let role = Role::factory().create().await?;
    let publish = create!(Permission { name: "publish posts" }).await?;
    let edit = create!(Permission { name: "edit posts" }).await?;
    role.permissions().attach([&publish]).await?;

    app.put(url(&role))
        .from(&url(&role))
        .acting_as(&assigner)
        .form([("permissions[]", edit.id.to_string())])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(granted(&role).await?, [edit.id]);

    app.put(url(&role))
        .from(&url(&role))
        .acting_as(&assigner)
        .json(json!({ "permissions": [] }))
        .await
        .assert_redirect_back_without_errors();
    assert!(granted(&role).await?.is_empty(), "an empty list clears the role");

    app.put(url(&role))
        .acting_as(&assigner)
        .json(json!({}))
        .await
        .assert_invalid(&["permissions"]);
    Ok(())
}

#[laravel::test]
async fn a_protected_role_keeps_its_protected_permissions(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;
    let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let before = granted(&super_admin).await?;

    app.put(url(&super_admin))
        .from(&url(&super_admin))
        .acting_as(&assigner)
        .json(json!({ "permissions": [] }))
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(granted(&super_admin).await?, before);
    Ok(())
}

#[laravel::test]
async fn an_unknown_permission_is_refused(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;
    let role = Role::factory().create().await?;

    app.put(url(&role))
        .acting_as(&assigner)
        .json(json!({ "permissions": [u32::MAX] }))
        .await
        .assert_status(422)
        .assert_invalid(&["permissions.0"]);
    Ok(())
}

#[laravel::test]
async fn the_role_permissions_page_props(app: Application) -> laravel::Result<()> {
    let root = root().await?;
    let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;

    let page = app.get(url(&super_admin)).acting_as(&root).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".auth.user.id" => "[id]",
        ".role.id" => "[id]",
        ".permissionIds[]" => "[id]",
        ".permissions[].id" => "[id]",
    });
    Ok(())
}
