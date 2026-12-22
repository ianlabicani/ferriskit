use std::collections::HashMap;

use app::features::connected_apps::AppClient;
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// RFC 7636's own example (appendix B).
pub const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
pub const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
pub const CALLBACK: &str = "https://partner.test/callback";

/// The query string an app opens `/oauth/authorize` with.
pub fn asking(client: &AppClient, change: &[(&str, &str)]) -> String {
    let id = client.id.to_string();
    let mut query = HashMap::from([
        ("response_type", "code"),
        ("client_id", id.as_str()),
        ("redirect_uri", CALLBACK),
        ("state", "state-123"),
        ("code_challenge", CHALLENGE),
        ("code_challenge_method", "S256"),
    ]);
    query.extend(change.iter().copied());
    let query: Vec<String> = query.iter().map(|(name, value)| format!("{name}={value}")).collect();
    format!("/oauth/authorize?{}", query.join("&"))
}

/// The user's answer, as the page sends it.
pub fn answer(client: &AppClient) -> [(&'static str, String); 4] {
    [
        ("client_id", client.id.to_string()),
        ("redirect_uri", CALLBACK.to_string()),
        ("state", "a b&c".to_string()),
        ("code_challenge", CHALLENGE.to_string()),
    ]
}

/// Types the password again, as the approval page asks.
pub async fn confirmed(app: &Application, user: &User) -> TestResponse {
    app.post("/confirm-password")
        .acting_as(user)
        .form([("password", "password")])
        .await
}

/// Approves `client` as `user`, and returns the code the app is sent.
pub async fn approve(app: &Application, user: &User, client: &AppClient) -> String {
    let session = confirmed(app, user).await;
    let response = app
        .post("/oauth/authorize")
        .acting_as(user)
        .with_cookies_from(&session)
        .form(answer(client))
        .await;
    let location = response.header("location").expect("a redirect").to_string();
    let query = location
        .strip_prefix("https://partner.test/callback?")
        .expect("the app's address");
    let code = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("code="))
        .expect("a code");
    code.replace("%2B", "+").replace("%2F", "/").replace("%3D", "=")
}

/// Sends the token endpoint a form, with `change` over a good exchange of `code`.
pub async fn exchange(
    app: &Application,
    client: &AppClient,
    code: &str,
    change: &[(&'static str, &str)],
) -> TestResponse {
    let id = client.id.to_string();
    let mut form = HashMap::from([
        ("grant_type", "authorization_code"),
        ("client_id", id.as_str()),
        ("code", code),
        ("redirect_uri", CALLBACK),
        ("code_verifier", VERIFIER),
    ]);
    form.extend(change.iter().copied());
    app.post("/oauth/token").form(form).await
}

pub async fn refresh(app: &Application, client: &AppClient, token: &str) -> TestResponse {
    app.post("/oauth/token")
        .form([
            ("grant_type", "refresh_token"),
            ("client_id", client.id.to_string().as_str()),
            ("refresh_token", token),
        ])
        .await
}

/// Connects `client` to `user`, and returns its access and refresh tokens.
pub async fn connect(app: &Application, user: &User, client: &AppClient) -> (String, String) {
    let code = approve(app, user, client).await;
    tokens(&exchange(app, client, &code, &[]).await.assert_ok().json())
}

pub fn tokens(answer: &Value) -> (String, String) {
    let token = |name: &str| answer[name].as_str().unwrap().to_string();
    (token("access_token"), token("refresh_token"))
}

pub async fn use_mcp(app: &Application, access_token: &str) -> TestResponse {
    app.post("/mcp")
        .token(access_token)
        .json(serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
        .await
}
