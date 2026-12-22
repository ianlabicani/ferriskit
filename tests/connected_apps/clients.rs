//! How an app finds the sign-in, and registers.

use app::features::access_control::Actor;
use app::features::connected_apps::{AppClient, AppGrant, DeleteUnapprovedAppClientsAction, DisconnectAppAction};
use app::models::User;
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
        json!(["https://good.test/", "javascript://good.test/"]),
        json!([7]),
        json!(vec!["https://good.test/"; 11]),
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
