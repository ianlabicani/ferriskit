use app::features::access_control::{Permission, Role, SystemPermission};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{root, user_with};

const PERMISSIONS: &str = "/settings/permissions";

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get(PERMISSIONS).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_who_do_not_manage_permissions_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = user_with(&[SystemPermission::ManageRoles, SystemPermission::AssignPermissions]).await?;

    app.get(PERMISSIONS).acting_as(&user).await.assert_forbidden();
    app.post(PERMISSIONS)
        .acting_as(&user)
        .form([("name", "publish posts")])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_permission_manager_sees_permissions_and_every_ability(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;

    app.get(PERMISSIONS)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Settings/Permissions/Index")
        .equals("can", json!({ "create": true, "update": true, "delete": true }))
        .has_count("permissions", SystemPermission::ALL.len());
    Ok(())
}

#[laravel::test]
async fn a_permission_is_created_with_a_trimmed_name_and_renamed(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;

    app.post(PERMISSIONS)
        .from(PERMISSIONS)
        .acting_as(&manager)
        .form([("name", "  publish posts ")])
        .await
        .assert_redirect_back_without_errors();
    let created = Permission::query()
        .filter(Permission::name.eq("publish posts"))
        .first_or_fail()
        .await?;

    app.patch(format!("{PERMISSIONS}/{}", created.id))
        .from(PERMISSIONS)
        .acting_as(&manager)
        .form([("name", "publish articles")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(Permission::find_or_fail(created.id).await?.name, "publish articles");
    Ok(())
}

#[laravel::test]
async fn a_taken_name_is_refused(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;

    app.post(PERMISSIONS)
        .from(PERMISSIONS)
        .acting_as(&manager)
        .form([("name", SystemPermission::AssignRoles.name())])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    Ok(())
}

#[laravel::test]
async fn a_protected_permission_is_neither_renamed_nor_deleted(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;
    let protected = Permission::query()
        .filter(Permission::name.eq(SystemPermission::AssignRoles.name()))
        .first_or_fail()
        .await?;
    let url = format!("{PERMISSIONS}/{}", protected.id);

    app.patch(&url)
        .from(PERMISSIONS)
        .acting_as(&manager)
        .form([("name", "x")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.delete(&url)
        .from(PERMISSIONS)
        .acting_as(&manager)
        .await
        .assert_redirect_back_with_errors(&["permission"]);
    assert_eq!(
        Permission::find_or_fail(protected.id).await?.name,
        SystemPermission::AssignRoles.name()
    );
    Ok(())
}

#[laravel::test]
async fn an_unused_permission_is_deleted_and_a_granted_one_is_not(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;
    let unused = create!(Permission { name: "publish posts" }).await?;
    let granted = create!(Permission { name: "edit posts" }).await?;
    Role::factory().create().await?.permissions().attach([&granted]).await?;

    app.delete(format!("{PERMISSIONS}/{}", unused.id))
        .from(PERMISSIONS)
        .acting_as(&manager)
        .await
        .assert_redirect_back_without_errors();
    app.delete(format!("{PERMISSIONS}/{}", granted.id))
        .from(PERMISSIONS)
        .acting_as(&manager)
        .await
        .assert_redirect_back_with_errors(&["permission"]);

    assert!(Permission::find(unused.id).await?.is_none());
    assert!(Permission::find(granted.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn permissions_are_searched_25_a_page_keeping_the_search(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManagePermissions]).await?;
    for number in 0..30 {
        create!(Permission {
            name: format!("report {number:02}")
        })
        .await?;
    }

    app.get(format!("{PERMISSIONS}?search=REPORT"))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("permissions", 25)
        .equals("pagination.total", 30)
        .satisfies("pagination.nextUrl", |url: String| url.contains("search=REPORT"));
    Ok(())
}

#[laravel::test]
async fn the_permissions_page_props(app: Application) -> laravel::Result<()> {
    let root = root().await?;

    let page = app.get(PERMISSIONS).acting_as(&root).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".auth.user.id" => "[id]",
        ".permissions[].id" => "[id]",
    });
    Ok(())
}
