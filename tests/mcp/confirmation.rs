use app::features::access_control::Role;
use app::features::access_control::SystemPermission::{AssignRoles, ManageRoles};
use app::features::accounts::ApiToken;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{member, ok, refused};

const DELETE: &str = "delete_role";

fn delete(role: &Role, token: &Value) -> Value {
    json!({ "role_id": role.id, "confirmation_token": token })
}

#[laravel::test]
async fn the_first_call_only_asks_and_the_confirmed_one_acts_once(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[ManageRoles]).await?;
    let role = create!(Role { name: "editor" }).await?;

    let asked = ok(&app, &token, DELETE, json!({ "role_id": role.id })).await;
    assert_eq!(asked["confirmed"], false);
    assert_eq!(asked["summary"], "Permanently delete the role \"editor\".");
    assert!(Role::find(role.id).await?.is_some());

    let first = ok(&app, &token, DELETE, delete(&role, &asked["confirmation_token"])).await;
    assert_eq!(first["confirmed"], true);
    assert!(Role::find(role.id).await?.is_none());

    // Acting again would be a 404: the role is gone.
    let repeated = ok(&app, &token, DELETE, delete(&role, &asked["confirmation_token"])).await;
    assert_eq!(repeated, first);
    Ok(())
}

#[laravel::test]
async fn a_token_is_only_good_for_its_own_call(app: Application) -> laravel::Result<()> {
    let (user, token) = member(&[ManageRoles, AssignRoles]).await?;
    let role = create!(Role { name: "editor" }).await?;
    let other = create!(Role { name: "author" }).await?;
    let asked = ok(&app, &token, DELETE, json!({ "role_id": role.id })).await;
    let confirmation = &asked["confirmation_token"];

    // Other details, another tool, and an invented token.
    for (tool, arguments) in [
        (DELETE, delete(&other, confirmation)),
        (
            "sync_user_roles",
            json!({ "user_id": user.id, "role_ids": [], "confirmation_token": confirmation }),
        ),
        (DELETE, delete(&role, &json!("made-up"))),
        (DELETE, delete(&role, &json!(role.id))),
    ] {
        let why = refused(&app, &token, tool, arguments).await;
        assert!(why.starts_with("confirmation_token: "), "{why}");
    }

    // Another user who may delete roles too.
    let colleague = app::models::User::factory().create().await?;
    colleague
        .roles()
        .sync([Role::first_where(Role::name.eq("tester")).await?.unwrap().id])
        .await?;
    let theirs = create!(ApiToken::factory() { user_id: colleague.id })
        .await?
        .plain_text()?;
    refused(&app, &theirs, DELETE, delete(&role, confirmation)).await;

    app.travel(11.minutes());
    refused(&app, &token, DELETE, delete(&role, confirmation)).await;
    assert_eq!(Role::query().count().await?, 3);
    Ok(())
}
