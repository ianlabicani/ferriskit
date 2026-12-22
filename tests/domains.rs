//! The optional split between the public site and the signed-in app (`src/config/domains.rs`).

use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PUBLIC: &str = "https://example.com";
const APP: &str = "https://app.example.com";

fn split() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_URL", PUBLIC),
            ("PUBLIC_DOMAIN", "example.com"),
            ("APP_DOMAIN", "app.example.com"),
        ])
        .create()
}

fn same() -> Application {
    app::testing::configure()
        .with_envs([("PUBLIC_DOMAIN", "example.com"), ("APP_DOMAIN", "example.com")])
        .create()
}

async fn signed_in_server_url(app: &Application, host: &str) -> String {
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "show_app_info" } });
    let answer: Value = app
        .post(format!("{host}/mcp/public"))
        .json(call)
        .await
        .assert_ok()
        .json();
    answer["result"]["structuredContent"]["signed_in_server_url"]
        .as_str()
        .unwrap()
        .to_string()
}

#[laravel::test(app = split)]
async fn each_page_answers_only_on_its_own_domain(app: Application) {
    app.get(format!("{PUBLIC}/")).await.assert_ok();
    app.get(format!("{PUBLIC}/login")).await.assert_not_found();
    app.get(format!("{PUBLIC}/api/version")).await.assert_not_found();
    app.post(format!("{PUBLIC}/mcp")).await.assert_not_found();

    app.get(format!("{APP}/"))
        .await
        .assert_redirect_to(format!("{APP}/dashboard"));
    app.get(format!("{APP}/login")).await.assert_ok();
    app.get(format!("{APP}/api/version")).await.assert_ok();
    app.post(format!("{APP}/mcp"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(format!("{APP}/mcp/public")).await.assert_not_found();

    let server: Value = app
        .get(format!("{APP}/.well-known/oauth-authorization-server"))
        .await
        .assert_ok()
        .json();
    assert_eq!(server["issuer"], APP);
    app.post(format!("{PUBLIC}/oauth/token")).await.assert_not_found();

    assert_eq!(signed_in_server_url(&app, PUBLIC).await, format!("{APP}/mcp"));
}

#[laravel::test(app = same)]
async fn the_same_domain_twice_is_no_split(app: Application) {
    app.get("/").await.assert_ok();
    app.get("/login").await.assert_ok();
    assert!(signed_in_server_url(&app, "").await.ends_with("/mcp"));
}
