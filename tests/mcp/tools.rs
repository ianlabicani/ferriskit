use app::features::access_control::Role;
use app::features::access_control::SystemPermission::{AssignPermissions, AssignRoles, ManagePermissions, ManageRoles};
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{member, ok, refused, send};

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
async fn roles_are_created_and_deleted(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[ManageRoles]).await?;
    let ana = User::factory().create().await?;

    let made = ok(&app, &token, "create_role", json!({ "name": "editor" })).await;
    let role = Role::first_where(Role::name.eq("editor")).await?.unwrap();
    assert_eq!(made["id"], json!(role.id));
    ana.roles().sync([role.id]).await?;

    // The Action's own rule, in its own words.
    let delete = json!({ "role_id": role.id });
    let mut again = delete.clone();
    again["confirmation_token"] = ok(&app, &token, "delete_role", delete.clone()).await["confirmation_token"].take();
    assert_eq!(
        refused(&app, &token, "delete_role", again).await,
        "This role is assigned to users; remove it from them first."
    );

    ana.roles().sync(Vec::<laravel::str::Uuid>::new()).await?;
    let deleted = confirmed(&app, &token, "delete_role", delete).await;
    assert_eq!(deleted["deleted_role_name"], "editor");
    Ok(())
}

/// An app confirms its own calls, so with either tool it could make its owner's helper a super admin for good.
#[laravel::test]
async fn no_tool_changes_who_may_do_what(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[ManageRoles, AssignPermissions, AssignRoles]).await?;

    let listed = send(&app, &token, "tools/list", json!({})).await;

    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "show_my_profile",
            "update_my_profile",
            "list_roles",
            "list_users",
            "list_permissions",
            "create_role",
            "delete_role",
        ]
    );
    Ok(())
}

/// Whoever changes the email can reset the password, and a client confirms its own calls.
#[laravel::test]
async fn a_name_changes_at_once_and_an_email_never(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (user, token) = member(&[]).await?;

    let changed = json!({ "name": "Ana", "email": "new@example.com" });
    let profile = ok(&app, &token, "update_my_profile", changed).await;

    assert_eq!(profile["name"], "Ana");
    assert_eq!(profile["email"], user.email);
    assert_eq!(profile["email_verified"], true);
    mail.assert_queued_times::<laravel::auth::VerificationEmail>(0);
    Ok(())
}
