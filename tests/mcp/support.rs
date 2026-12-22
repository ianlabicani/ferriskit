use app::features::access_control::{Permission, SystemPermission};
use app::features::accounts::ApiToken;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A user holding `permissions`, and their bearer token.
pub async fn member(permissions: &[SystemPermission]) -> laravel::Result<(User, String)> {
    let user = User::factory().create().await?;
    if !permissions.is_empty() {
        let role = create!(app::features::access_control::Role { name: "tester" }).await?;
        let mut ids = Vec::new();
        for permission in permissions {
            ids.push(
                create!(Permission {
                    name: permission.name()
                })
                .await?
                .id,
            );
        }
        role.permissions().sync(ids).await?;
        user.roles().sync([role.id]).await?;
    }
    let token = create!(ApiToken::factory() { user_id: user.id }).await?;
    Ok((user, token.plain_text()?))
}

pub async fn send(app: &Application, token: &str, method: &str, params: Value) -> Value {
    app.post("/mcp")
        .token(token)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
        .await
        .assert_ok()
        .json()
}

/// Calls a tool and returns its `result`.
pub async fn call(app: &Application, token: &str, tool: &str, arguments: Value) -> Value {
    send(
        app,
        token,
        "tools/call",
        json!({ "name": tool, "arguments": arguments }),
    )
    .await["result"]
        .take()
}

/// Calls a tool that must succeed, checks the result against the tool's output schema, and returns it.
pub async fn ok(app: &Application, token: &str, tool: &str, arguments: Value) -> Value {
    let mut result = call(app, token, tool, arguments).await;
    assert!(result.get("isError").is_none(), "{tool} failed: {result}");
    let result = result["structuredContent"].take();
    let definition = app::http::mcp::APP
        .tools
        .iter()
        .find(|listed| listed.name == tool)
        .map(|listed| (listed.definition)())
        .expect("a listed tool");
    matches_schema(tool, &result, &definition["outputSchema"]);
    result
}

/// Calls a tool that must refuse, and returns why.
pub async fn refused(app: &Application, token: &str, tool: &str, arguments: Value) -> String {
    let result = call(app, token, tool, arguments).await;
    assert_eq!(result["isError"], true, "{tool} was not refused: {result}");
    result["content"][0]["text"].as_str().unwrap().to_string()
}

fn matches_schema(at: &str, value: &Value, schema: &Value) {
    match value {
        Value::Object(fields) => {
            for (field, value) in fields {
                let described = &schema["properties"][field];
                assert!(!described.is_null(), "{at}.{field} is missing from the output schema");
                matches_schema(&format!("{at}.{field}"), value, described);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| matches_schema(at, item, &schema["items"])),
        Value::String(_) => assert_eq!(schema["type"], "string", "{at}"),
        Value::Bool(_) => assert_eq!(schema["type"], "boolean", "{at}"),
        Value::Number(_) => assert_eq!(schema["type"], "integer", "{at}"),
        Value::Null => panic!("{at} is null"),
    }
}
