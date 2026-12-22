//! How an app finds the sign-in, and registers.

use app::features::access_control::Actor;
use app::features::connected_apps::{AppClient, AppGrant, DeleteUnapprovedAppClientsAction, DisconnectAppAction};
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::approve;

#[laravel::test]
async fn an_app_finds_the_sign_in_from_a_refused_call(app: Application) {
    let refused = app.post("/mcp").json(json!({})).await;
    refused.assert_unauthorized().assert_header(
        "WWW-Authenticate",
        r#"Bearer resource_metadata="http://localhost:8000/.well-known/oauth-protected-resource/mcp", scope="mcp:use""#,
    );

    let resource: Value = app
        .get("/.well-known/oauth-protected-resource/mcp")
        .await
        .assert_ok()
        .json();
    assert_eq!(resource["resource"], "http://localhost:8000/mcp");
    assert_eq!(resource["authorization_servers"], json!(["http://localhost:8000"]));

    let server: Value = app
        .get("/.well-known/oauth-authorization-server")
        .await
        .assert_ok()
        .json();
    insta::assert_json_snapshot!(server);
}

#[laravel::test]
async fn an_app_registers_with_a_name_that_cannot_hide_anything(app: Application) -> laravel::Result<()> {
    let answer: Value = app
        .post("/oauth/register")
        .json(json!({
            "client_name": "Claude\u{202e}\n",
            "redirect_uris": ["https://claude.ai/callback"],
            "token_endpoint_auth_method": "client_secret_post",
        }))
        .await
        .assert_created()
        .json();

    assert_eq!(answer["client_name"], "Claude");
    assert_eq!(answer["token_endpoint_auth_method"], "none");
    assert!(answer.get("client_secret").is_none());
    let client = AppClient::query().first_or_fail().await?;
    assert_eq!(answer["client_id"], client.id.to_string());
    assert!(client.may_redirect_to("https://claude.ai/callback"));
    Ok(())
}

#[laravel::test]
async fn an_app_must_name_addresses_it_may_be_answered_at(app: Application) -> laravel::Result<()> {
    for redirect_uris in [
        json!(null),
        json!([]),
        json!(["https://claude.ai/", "javascript://claude.ai/"]),
        json!([7]),
        json!(vec!["https://claude.ai/"; 11]),
    ] {
        let answer: Value = app
            .post("/oauth/register")
            .json(json!({ "redirect_uris": redirect_uris }))
            .await
            .assert_bad_request()
            .json();
        assert_eq!(answer["error"], "invalid_redirect_uri", "{redirect_uris}");
    }
    assert_eq!(AppClient::query().count().await?, 0);
    Ok(())
}

async fn register(app: &Application, redirect_uri: &str) -> TestResponse {
    app.post("/oauth/register")
        .json(json!({ "client_name": "Claude", "redirect_uris": [redirect_uri] }))
        .await
}

/// Otherwise any site could call itself Claude and ask users to approve it.
#[laravel::test]
async fn an_app_registers_only_to_be_answered_at_a_trusted_site(app: Application) -> laravel::Result<()> {
    for uri in [
        "https://evil.test/callback",
        "https://claude.ai.evil.test/callback",
        "https://evil.claude.ai/callback",
        "https://claude.ai:8443/callback",
        "http://evil.test/callback",
        "com.example.app://callback",
    ] {
        let answer: Value = register(&app, uri).await.assert_bad_request().json();
        assert_eq!(answer["error"], "invalid_redirect_uri", "{uri}");
    }
    assert_eq!(AppClient::query().count().await?, 0);

    // Past the limit on registrations.
    app.travel(2.minutes());
    for uri in [
        "https://claude.ai/api/mcp/auth_callback",
        "https://chatgpt.com/connector_platform_oauth_redirect",
        "http://localhost:33418/callback",
        "http://127.0.0.1:9/callback",
        "cursor://anysphere.cursor-mcp/oauth/callback",
    ] {
        register(&app, uri).await.assert_created();
    }
    Ok(())
}

fn trusting_more_apps() -> Application {
    app::testing::configure()
        .with_envs([("TRUSTED_APPS", "https://partner.test:8443, com.example.app://")])
        .create()
}

#[laravel::test(app = trusting_more_apps)]
async fn the_owner_can_trust_more_apps(app: Application) {
    register(&app, "https://partner.test:8443/cb").await.assert_created();
    register(&app, "com.example.app://callback").await.assert_created();
    register(&app, "https://claude.ai/callback").await.assert_created();
    register(&app, "https://partner.test/cb").await.assert_bad_request();
}

#[test]
fn an_entry_that_is_not_one_site_or_app_stops_the_app_from_starting() {
    for entry in [
        "*",
        "https://",
        "https://*.partner.test",
        "https://partner.test/cb",
        "http://partner.test",
        "partner.test",
        "https://partner.test:",
        "https://partner.test:abc",
        "https://partner.test:+443",
        "https://partner.test:0",
        "https://partner.test:1:2",
        "myapp://",
    ] {
        let started =
            std::panic::catch_unwind(|| app::testing::configure().with_envs([("TRUSTED_APPS", entry)]).create());
        assert!(started.is_err(), "{entry}");
    }
}

/// Anyone may register any number of apps, so those nobody approves must not pile up.
#[laravel::test]
async fn an_app_nobody_approved_in_a_week_is_forgotten(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let unwanted = AppClient::factory().create().await?;
    let connected = AppClient::factory().create().await?;
    approve(&app, &user, &connected).await;
    let disconnected = AppClient::factory().create().await?;
    approve(&app, &user, &disconnected).await;
    DisconnectAppAction
        .handle(&Actor::trusted(user), disconnected.id)
        .await?;
    // Connected before approvals were noted on the app.
    let older = AppGrant::factory().create().await?.app_client_id;
    app.travel((8 * 24).hours());
    let recent = AppClient::factory().create().await?;

    DeleteUnapprovedAppClientsAction.handle().await?;

    assert!(AppClient::find(unwanted.id).await?.is_none());
    for kept in [connected.id, disconnected.id, older, recent.id] {
        assert!(AppClient::find(kept).await?.is_some());
    }
    Ok(())
}

#[laravel::test]
async fn approvals_that_ran_out_are_cleared_away(app: Application) -> laravel::Result<()> {
    let ended = AppGrant::factory().create().await?;
    app.travel_to(ended.expires_at + 1.minutes());
    let working = AppGrant::factory().create().await?;

    app::features::connected_apps::DeleteEndedAppGrantsAction
        .handle()
        .await?;

    assert!(AppGrant::find(ended.id).await?.is_none());
    assert!(AppGrant::find(working.id).await?.is_some());
    Ok(())
}
