use app::features::access_control::{Role, SUPER_ADMIN, SystemPermission};
use app::models::User;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{root, user_with};

const USERS: &str = "/settings/users";

fn roles_url(user: &User) -> String {
    format!("{USERS}/{}/roles", user.id)
}

async fn super_admin() -> laravel::Result<Role> {
    Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await
}

async fn held(user: &User) -> laravel::Result<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = user.roles().get().await?.iter().map(|role| role.id).collect();
    ids.sort();
    Ok(ids)
}

#[laravel::test]
async fn assigning_roles_needs_assign_roles(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles, SystemPermission::AssignPermissions]).await?;
    let target = User::factory().create().await?;

    app.get(USERS).acting_as(&manager).await.assert_forbidden();
    app.put(roles_url(&target))
        .acting_as(&manager)
        .json(json!({ "roles": [] }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn users_are_listed_with_their_roles_and_every_role(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;
    let editor = create!(Role { name: "editor" }).await?;
    let ada = create!(User::factory() { name: "Ada" }).await?;
    ada.roles().attach([&editor]).await?;

    app.get(format!("{USERS}?role={}", editor.id))
        .acting_as(&assigner)
        .await
        .assert_inertia()
        .component("Settings/Users/Index")
        .has_count("users", 1)
        .equals("users.0.name", "Ada")
        .equals("users.0.roleIds", [editor.id])
        .equals("filters.role", editor.id)
        .satisfies("roles", |roles: Vec<serde_json::Value>| {
            roles.iter().any(|role| role["name"] == "editor")
        });
    Ok(())
}

#[laravel::test]
async fn users_are_searched_by_name_or_email(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;
    create!(User::factory() { name: "Grace", email: "grace@example.com" }).await?;

    app.get(format!("{USERS}?search=GRACE@"))
        .acting_as(&assigner)
        .await
        .assert_inertia()
        .has_count("users", 1)
        .equals("users.0.name", "Grace");
    Ok(())
}

/// Query filters are lenient (Laravel Rust `requests.md`, "Query strings"): a stale or mistyped
/// filter is dropped, and the page lists everyone rather than failing.
#[laravel::test]
async fn a_role_filter_that_is_not_a_number_is_dropped(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;

    app.get(format!("{USERS}?role=editors"))
        .acting_as(&assigner)
        .await
        .assert_inertia()
        .equals("filters.role", serde_json::Value::Null)
        .has_count("users", 2);
    Ok(())
}

#[laravel::test]
async fn a_users_roles_are_replaced(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;
    let editor = create!(Role { name: "editor" }).await?;
    let target = User::factory().create().await?;

    app.put(roles_url(&target))
        .from(USERS)
        .acting_as(&assigner)
        .json(json!({ "roles": [editor.id] }))
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(held(&target).await?, [editor.id]);

    app.put(roles_url(&target))
        .acting_as(&assigner)
        .json(json!({}))
        .await
        .assert_invalid(&["roles"]);
    Ok(())
}

#[laravel::test]
async fn an_actor_cannot_grant_a_role_beyond_their_own_permissions(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;
    let super_admin = super_admin().await?;

    app.put(roles_url(&assigner))
        .from(USERS)
        .acting_as(&assigner)
        .form([("roles[]", super_admin.id.to_string())])
        .await
        .assert_redirect_back_with_errors(&["roles"]);
    assert!(!held(&assigner).await?.contains(&super_admin.id));
    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_keeps_the_role(app: Application) -> laravel::Result<()> {
    let root = root().await?;

    app.put(roles_url(&root))
        .from(USERS)
        .acting_as(&root)
        .json(json!({ "roles": [] }))
        .await
        .assert_status(422)
        .assert_invalid(&["roles"]);
    assert_eq!(held(&root).await?, [super_admin().await?.id]);
    Ok(())
}

#[laravel::test]
async fn an_unknown_role_is_refused(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignRoles]).await?;
    let target = User::factory().create().await?;

    app.put(roles_url(&target))
        .acting_as(&assigner)
        .json(json!({ "roles": [u32::MAX] }))
        .await
        .assert_status(422)
        .assert_invalid(&["roles.0"]);
    Ok(())
}

#[laravel::test]
async fn the_users_page_props(app: Application) -> laravel::Result<()> {
    let root = root().await?;

    let page = app.get(USERS).acting_as(&root).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".auth.user.id" => "[id]",
        ".users[].id" => "[id]",
        ".users[].roleIds[]" => "[id]",
        ".roles[].id" => "[id]",
    });
    Ok(())
}
