use app::features::accounts::ApiToken;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{call, member, ok, refused, send};

fn ping() -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" })
}

#[laravel::test]
async fn the_signed_in_server_needs_a_token_and_a_verified_email(app: Application) -> laravel::Result<()> {
    app.post("/mcp").json(ping()).await.assert_unauthorized();
    app.post("/mcp")
        .token("made-up")
        .json(ping())
        .await
        .assert_unauthorized();

    let unverified = User::factory().unverified().create().await?;
    let token = create!(ApiToken::factory() { user_id: unverified.id }).await?;
    app.post("/mcp")
        .token(token.plain_text()?)
        .json(ping())
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_client_connects_and_lists_the_tools(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[]).await?;

    let hello = send(&app, &token, "initialize", json!({ "protocolVersion": "2025-06-18" })).await;
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    for capability in ["tools", "resources", "prompts"] {
        assert!(hello["result"]["capabilities"][capability].is_object(), "{capability}");
    }
    let newer = send(&app, &token, "initialize", json!({ "protocolVersion": "2099-01-01" })).await;
    assert_eq!(newer["result"]["protocolVersion"], "2025-11-25");

    app.post("/mcp")
        .token(&token)
        .json(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .await
        .assert_status(202);

    let listed = send(&app, &token, "tools/list", json!({})).await;
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 7);
    Ok(())
}

#[laravel::test]
async fn what_the_server_does_not_know_is_a_protocol_error(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[]).await?;

    assert_eq!(
        send(&app, &token, "completion/complete", json!({})).await["error"]["code"],
        -32601
    );
    let unknown = send(&app, &token, "tools/call", json!({ "name": "nope" })).await;
    assert_eq!(unknown["error"]["code"], -32602);
    // The public server's tools are not on this one.
    let public = send(&app, &token, "tools/call", json!({ "name": "show_app_info" })).await;
    assert_eq!(public["error"]["code"], -32602);
    Ok(())
}

#[laravel::test]
async fn bad_arguments_are_explained_by_field(app: Application) -> laravel::Result<()> {
    use app::features::access_control::SystemPermission::ManageRoles;
    let (_, token) = member(&[ManageRoles]).await?;

    let empty = refused(&app, &token, "create_role", json!({ "name": "" })).await;
    assert!(empty.starts_with("name: "), "{empty}");
    let missing = refused(&app, &token, "delete_role", json!({})).await;
    assert!(
        missing.starts_with("arguments: ") && missing.contains("role_id"),
        "{missing}"
    );
    create_editor_twice(&app, &token).await;
    assert!(call(&app, &token, "create_role", json!([])).await["isError"] == true);
    Ok(())
}

/// Spaces around a name do not make it another name.
async fn create_editor_twice(app: &Application, token: &str) {
    ok(app, token, "create_role", json!({ "name": "editor" })).await;
    let why = refused(app, token, "create_role", json!({ "name": " editor " })).await;
    assert!(why.starts_with("name: "), "{why}");
}

#[laravel::test]
async fn anyone_may_use_the_public_server(app: Application) {
    let hello: Value = app
        .post("/mcp/public")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }))
        .await
        .assert_ok()
        .json();
    assert_eq!(hello["result"]["capabilities"], json!({ "tools": {} }));
    let answer: Value = app
        .post("/mcp/public")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "show_app_info" } }))
        .await
        .assert_ok()
        .json();

    let info = &answer["result"]["structuredContent"];
    assert!(
        info["signed_in_server_url"].as_str().unwrap().ends_with("/mcp"),
        "{answer}"
    );
}

#[laravel::test]
async fn both_servers_are_throttled(app: Application) {
    let mut servers = 0;
    for route in app.routes().iter().filter(|route| route.uri.starts_with("/mcp")) {
        servers += 1;
        assert!(
            route.middleware.iter().any(|name| name.contains("Throttle")),
            "{}",
            route.uri
        );
    }
    assert_eq!(servers, 2);
}
