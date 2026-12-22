use app::features::access_control::SystemPermission::{AssignPermissions, AssignRoles, ManagePermissions, ManageRoles};
use app::features::access_control::{Permission, Role};
use app::models::User;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{member, ok, refused};

async fn confirmed(app: &Application, token: &str, tool: &str, mut arguments: Value) -> Value {
    let asked = ok(app, token, tool, arguments.clone()).await;
    arguments["confirmation_token"] = asked["confirmation_token"].clone();
    ok(app, token, tool, arguments).await
}

#[laravel::test]
async fn a_user_without_permissions_can_use_only_their_profile(app: Application) -> laravel::Result<()> {
    let (user, token) = member(&[]).await?;
    let id = user.id;

    assert_eq!(
        ok(&app, &token, "show_my_profile", json!({})).await["email"],
        user.email
    );
    for (tool, arguments) in [
        ("list_roles", json!({})),
        ("list_users", json!({})),
        ("list_permissions", json!({})),
        ("create_role", json!({ "name": "editor" })),
        ("delete_role", json!({ "role_id": id })),
        ("sync_user_roles", json!({ "user_id": id, "role_ids": [] })),
        ("sync_role_permissions", json!({ "role_id": id, "permission_ids": [] })),
    ] {
        assert_eq!(
            refused(&app, &token, tool, arguments).await,
            "This action is unauthorized.",
            "{tool}"
        );
    }
    assert_eq!(Role::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn the_lists_page_search_and_filter(app: Application) -> laravel::Result<()> {
    let (user, token) = member(&[ManageRoles, ManagePermissions, AssignRoles]).await?;
    let role = Role::query().first_or_fail().await?;
    User::factory().create().await?;

    let roles = ok(&app, &token, "list_roles", json!({ "search": "test" })).await;
    assert_eq!(roles["roles"][0]["permissions_count"], 3);
    let permissions = ok(&app, &token, "list_permissions", json!({})).await;
    assert_eq!(permissions["pagination"]["total"], 3);
    let users = ok(&app, &token, "list_users", json!({ "role_id": role.id })).await;
    assert_eq!(users["pagination"]["total"], 1);
    assert_eq!(users["users"][0]["id"], json!(user.id));
    assert_eq!(users["users"][0]["roles"][0]["name"], "tester");
    let beyond = ok(&app, &token, "list_users", json!({ "page": 2 })).await;
    assert_eq!(beyond["users"], json!([]));
    Ok(())
}

#[laravel::test]
async fn roles_are_created_granted_assigned_and_deleted(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[ManageRoles, AssignPermissions, AssignRoles]).await?;
    let permission = create!(Permission { name: "edit posts" }).await?;
    let ana = User::factory().create().await?;

    let role = ok(&app, &token, "create_role", json!({ "name": "editor" })).await;
    let granted = json!({ "role_id": role["id"], "permission_ids": [permission.id] });
    let grants = confirmed(&app, &token, "sync_role_permissions", granted).await;
    assert_eq!(grants["permissions"][0]["name"], "edit posts");

    let assigned = json!({ "user_id": ana.id, "role_ids": [role["id"]] });
    let held = confirmed(&app, &token, "sync_user_roles", assigned).await;
    assert_eq!(held["roles"][0]["name"], "editor");

    // The Action's own rule, in its own words.
    let delete = json!({ "role_id": role["id"] });
    let mut again = delete.clone();
    again["confirmation_token"] = ok(&app, &token, "delete_role", delete.clone()).await["confirmation_token"].take();
    assert_eq!(
        refused(&app, &token, "delete_role", again).await,
        "This role is assigned to users; remove it from them first."
    );

    confirmed(
        &app,
        &token,
        "sync_user_roles",
        json!({ "user_id": ana.id, "role_ids": [] }),
    )
    .await;
    let deleted = confirmed(&app, &token, "delete_role", delete).await;
    assert_eq!(deleted["deleted_role_name"], "editor");
    Ok(())
}

#[laravel::test]
async fn a_name_changes_at_once_and_an_email_after_confirmation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (user, token) = member(&[]).await?;

    let renamed = ok(
        &app,
        &token,
        "update_my_profile",
        json!({ "name": "Ana", "email": user.email }),
    )
    .await;
    assert_eq!(renamed["name"], "Ana");
    mail.assert_queued_times::<laravel::auth::VerificationEmail>(0);

    let changed = json!({ "name": "Ana", "email": "New@example.com" });
    let profile = confirmed(&app, &token, "update_my_profile", changed).await;
    assert_eq!(profile["email"], "new@example.com");
    assert_eq!(profile["email_verified"], false);
    mail.assert_queued::<laravel::auth::VerificationEmail>();
    Ok(())
}

#[laravel::test]
async fn another_accounts_email_is_refused(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[]).await?;
    let ana = User::factory().create().await?;

    let mut taken = json!({ "name": "Ana", "email": ana.email });
    taken["confirmation_token"] =
        ok(&app, &token, "update_my_profile", taken.clone()).await["confirmation_token"].take();
    let why = refused(&app, &token, "update_my_profile", taken).await;
    assert!(why.starts_with("email: Another account"), "{why}");
    Ok(())
}
