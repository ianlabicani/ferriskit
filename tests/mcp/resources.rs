use app::features::access_control::SystemPermission::{AssignPermissions, AssignRoles, ManageRoles};
use app::features::access_control::{Permission, Role};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{member, send};

#[laravel::test]
async fn a_role_is_listed_and_read_with_its_permissions(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[AssignPermissions]).await?;
    let editor = create!(Role { name: "editor" }).await?;
    let publish = create!(Permission { name: "publish posts" }).await?;
    let delete = create!(Permission { name: "delete posts" }).await?;
    editor.permissions().sync([publish.id, delete.id]).await?;
    let uri = format!("app://roles/{}", editor.id);

    let listed = send(&app, &token, "resources/list", json!({})).await;
    assert_eq!(listed["result"]["resources"][0]["uri"], uri);
    assert_eq!(listed["result"]["resources"][0]["name"], "editor");
    let templates = send(&app, &token, "resources/templates/list", json!({})).await;
    assert_eq!(
        templates["result"]["resourceTemplates"][0]["uriTemplate"],
        "app://roles/{id}"
    );

    let read = send(&app, &token, "resources/read", json!({ "uri": uri })).await;
    let content = &read["result"]["contents"][0];
    assert_eq!(content["uri"], uri);
    assert_eq!(content["mimeType"], "application/json");
    let role: Value = serde_json::from_str(content["text"].as_str().unwrap())?;
    assert_eq!(
        role,
        json!({
            "id": editor.id,
            "name": "editor",
            "is_protected": false,
            "permissions": [
                { "id": delete.id, "name": "delete posts" },
                { "id": publish.id, "name": "publish posts" },
            ],
        })
    );
    Ok(())
}

#[laravel::test]
async fn every_page_of_roles_is_reached_by_its_cursor(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[AssignPermissions]).await?;
    Role::factory().count(30).create().await?;

    let first = send(&app, &token, "resources/list", json!({})).await["result"].take();
    let second = send(&app, &token, "resources/list", json!({ "cursor": first["nextCursor"] })).await["result"].take();

    assert_eq!(first["resources"].as_array().unwrap().len(), 25);
    assert_eq!(second["resources"].as_array().unwrap().len(), 6);
    assert!(second.get("nextCursor").is_none(), "{second}");
    let made_up = send(&app, &token, "resources/list", json!({ "cursor": "made-up" })).await;
    assert_eq!(made_up["error"]["code"], -32602);
    Ok(())
}

/// The site shows what a role allows only to those who may change it.
#[laravel::test]
async fn only_who_may_assign_permissions_sees_what_a_role_allows(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[ManageRoles, AssignRoles]).await?;
    let role = Role::query().first_or_fail().await?;

    let listed = send(&app, &token, "resources/list", json!({})).await;
    assert_eq!(listed["result"]["resources"], json!([]));
    let missing = "00000000-0000-0000-0000-000000000000".to_string();
    for id in [role.id.to_string(), missing] {
        let read = send(
            &app,
            &token,
            "resources/read",
            json!({ "uri": format!("app://roles/{id}") }),
        )
        .await;
        assert_eq!(read["error"]["message"], "This action is unauthorized.", "{read}");
    }
    Ok(())
}

#[laravel::test]
async fn an_address_that_leads_nowhere_is_not_found(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[AssignPermissions]).await?;

    for uri in [
        json!("app://roles/00000000-0000-0000-0000-000000000000"),
        json!("app://roles/nope"),
        json!("app://users/00000000-0000-0000-0000-000000000000"),
        json!("file:///etc/passwd"),
        json!(null),
    ] {
        let read = send(&app, &token, "resources/read", json!({ "uri": uri })).await;
        assert_eq!(read["error"]["code"], -32002, "{uri}: {read}");
        assert_eq!(read["error"]["data"]["uri"], uri);
    }
    Ok(())
}
