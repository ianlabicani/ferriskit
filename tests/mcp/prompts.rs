use app::features::access_control::SystemPermission::{AssignPermissions, AssignRoles};
use app::features::access_control::{Permission, Role};
use app::features::accounts::ApiToken;
use app::http::mcp::APP;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{member, send};

#[laravel::test]
async fn the_access_review_names_only_what_the_server_has(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[AssignPermissions, AssignRoles]).await?;

    let listed = send(&app, &token, "prompts/list", json!({})).await;
    assert_eq!(listed["result"]["prompts"][0]["name"], "review_access");
    let got = send(&app, &token, "prompts/get", json!({ "name": "review_access" })).await;

    let message = &got["result"]["messages"][0];
    assert_eq!(message["role"], "user");
    let text = message["content"]["text"].as_str().unwrap();
    for tool in ["list_roles", "list_users"] {
        assert!(APP.tools.iter().any(|listed| listed.name == tool), "{tool}");
        assert!(text.contains(tool), "{tool}");
    }
    let templates = send(&app, &token, "resources/templates/list", json!({})).await;
    let role = templates["result"]["resourceTemplates"][0]["uriTemplate"]
        .as_str()
        .unwrap();
    assert!(text.contains(role), "{role}");
    Ok(())
}

#[laravel::test]
async fn a_prompt_is_refused_to_who_cannot_follow_it(app: Application) -> laravel::Result<()> {
    for permission in [AssignPermissions, AssignRoles] {
        let user = User::factory().create().await?;
        let role = Role::factory().create().await?;
        let granted = create!(Permission {
            name: permission.name()
        })
        .await?;
        role.permissions().sync([granted.id]).await?;
        user.roles().sync([role.id]).await?;
        let token = create!(ApiToken::factory() { user_id: user.id }).await?;

        let token = token.plain_text()?;
        let listed = send(&app, &token, "prompts/list", json!({})).await;
        assert_eq!(listed["result"]["prompts"], json!([]));
        let got = send(&app, &token, "prompts/get", json!({ "name": "review_access" })).await;
        assert_eq!(got["error"]["message"], "This action is unauthorized.", "{got}");
    }
    Ok(())
}

#[laravel::test]
async fn an_unknown_prompt_is_a_protocol_error(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[]).await?;

    let got = send(&app, &token, "prompts/get", json!({ "name": "nope" })).await;
    assert_eq!(got["error"]["code"], -32602);
    Ok(())
}
