use app::features::access_control::{Role, SUPER_ADMIN, SystemPermission};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{root, user_with};

const ROLES: &str = "/settings/roles";

async fn super_admin() -> laravel::Result<Role> {
    Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get(ROLES).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_without_role_permissions_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = user_with(&[SystemPermission::AssignRoles]).await?;

    app.get(ROLES).acting_as(&user).await.assert_forbidden();
    app.post(ROLES)
        .acting_as(&user)
        .form([("name", "editor")])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_role_manager_sees_roles_and_every_role_ability_but_assignment(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;

    app.get(ROLES)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Settings/Roles/Index")
        .equals(
            "can",
            json!({ "create": true, "update": true, "delete": true, "assignPermissions": false }),
        )
        .first("roles", |role| role.has("name").missing("createdAt").etc());
    Ok(())
}

#[laravel::test]
async fn an_assignment_only_user_lists_roles_but_cannot_change_them(app: Application) -> laravel::Result<()> {
    let assigner = user_with(&[SystemPermission::AssignPermissions]).await?;

    app.get(ROLES).acting_as(&assigner).await.assert_inertia().equals(
        "can",
        json!({ "create": false, "update": false, "delete": false, "assignPermissions": true }),
    );
    app.post(ROLES)
        .acting_as(&assigner)
        .form([("name", "editor")])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_role_is_created_with_a_trimmed_name(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;

    app.post(ROLES)
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "  editor  ")])
        .await
        .assert_redirect_back_without_errors();

    assert!(Role::query().filter(Role::name.eq("editor")).exists().await?);
    Ok(())
}

#[laravel::test]
async fn a_saved_role_flashes_a_toast(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;

    app.post(ROLES)
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "editor")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "success", "message": "Role created." }));
    Ok(())
}

#[laravel::test]
async fn a_taken_name_is_refused(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    create!(Role { name: "editor" }).await?;

    app.post(ROLES)
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "editor")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    Ok(())
}

#[laravel::test]
async fn a_role_is_renamed_and_may_keep_its_own_name(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let role = create!(Role { name: "editor" }).await?;
    let url = format!("{ROLES}/{}", role.id);

    app.patch(&url)
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "editor")])
        .await
        .assert_redirect_back_without_errors();
    app.patch(&url)
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "author")])
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(Role::find_or_fail(role.id).await?.name, "author");
    Ok(())
}

#[laravel::test]
async fn a_protected_role_is_not_renamed(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let role = super_admin().await?;

    app.patch(format!("{ROLES}/{}", role.id))
        .from(ROLES)
        .acting_as(&manager)
        .form([("name", "owner")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    assert_eq!(super_admin().await?.id, role.id);
    Ok(())
}

#[laravel::test]
async fn an_unused_role_is_deleted(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let role = create!(Role { name: "editor" }).await?;

    app.delete(format!("{ROLES}/{}", role.id))
        .from(ROLES)
        .acting_as(&manager)
        .await
        .assert_redirect_back_without_errors();
    assert!(Role::find(role.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_protected_or_held_role_is_not_deleted(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    let held = create!(Role { name: "editor" }).await?;
    User::factory().create().await?.roles().attach([&held]).await?;

    for role in [super_admin().await?, held] {
        app.delete(format!("{ROLES}/{}", role.id))
            .from(ROLES)
            .acting_as(&manager)
            .await
            .assert_redirect_back_with_errors(&["role"]);
        assert!(Role::find(role.id).await?.is_some());
    }
    Ok(())
}

#[laravel::test]
async fn an_api_client_gets_a_broken_rule_as_a_422_on_its_field(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;

    app.delete(format!("{ROLES}/{}", super_admin().await?.id))
        .header("Accept", "application/json")
        .acting_as(&manager)
        .await
        .assert_status(422)
        .assert_invalid(&["role"]);
    Ok(())
}

#[laravel::test]
async fn an_expired_form_goes_back_with_a_notice(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;

    app.post(ROLES)
        .from(ROLES)
        .header("sec-fetch-site", "cross-site")
        .header("X-Inertia", "true")
        .acting_as(&manager)
        .form([("name", "editor")])
        .await
        .assert_status(303)
        .assert_redirect_to(ROLES)
        .assert_session_has("status", "The page expired. Please try again.");
    assert!(!Role::query().filter(Role::name.eq("editor")).exists().await?);
    Ok(())
}

#[laravel::test]
async fn roles_are_searched_and_listed_25_a_page_keeping_the_search(app: Application) -> laravel::Result<()> {
    let manager = user_with(&[SystemPermission::ManageRoles]).await?;
    for number in 0..30 {
        create!(Role {
            name: format!("team-{number:02}")
        })
        .await?;
    }

    app.get(format!("{ROLES}?search=TEAM"))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("roles", 25)
        .equals("filters.search", "TEAM")
        .equals("pagination.total", 30)
        .satisfies("pagination.nextUrl", |url: String| {
            url.contains("search=TEAM") && url.contains("page=2")
        });
    Ok(())
}

#[laravel::test]
async fn the_roles_page_props(app: Application) -> laravel::Result<()> {
    let root = root().await?;
    create!(Role { name: "editor" }).await?;

    let page = app.get(ROLES).acting_as(&root).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".auth.user.id" => "[id]",
        ".roles[].id" => "[id]",
    });
    Ok(())
}

#[laravel::test]
async fn a_malformed_role_id_is_not_found(app: Application) -> laravel::Result<()> {
    let root = root().await?;

    app.delete(format!("{ROLES}/1"))
        .acting_as(&root)
        .await
        .assert_not_found();
    Ok(())
}
