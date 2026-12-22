//! Trading a code or a refresh token for tokens, and what they open.

use app::events::PasswordNoLongerEnough;
use app::features::accounts::ApiToken;
use app::features::connected_apps::{AppClient, AppGrant};
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;

use crate::support::{VERIFIER, approve, connect, exchange, refresh, tokens, use_mcp};

async fn pair() -> laravel::Result<(User, AppClient)> {
    Ok((User::factory().create().await?, AppClient::factory().create().await?))
}

fn refused(response: &TestResponse, error: &str) {
    let answer: Value = response.assert_bad_request().json();
    assert_eq!(answer["error"], error, "{answer}");
}

#[laravel::test]
async fn an_approved_app_uses_the_tools_as_the_user_and_nothing_else(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let code = approve(&app, &user, &client).await;

    let response = exchange(&app, &client, &code, &[]).await;
    response.assert_ok().assert_header("cache-control", "no-store");
    let answer: Value = response.json();
    assert_eq!(
        (&answer["token_type"], &answer["expires_in"]),
        (&"Bearer".into(), &3600.into())
    );

    let (access, refresh) = tokens(&answer);
    use_mcp(&app, &access).await.assert_ok();
    app.get("/api/v1/user").token(&access).await.assert_unauthorized();
    // One kind of credential never passes for another.
    use_mcp(&app, &refresh).await.assert_unauthorized();
    use_mcp(&app, &code).await.assert_unauthorized();
    assert!(AppGrant::query().first_or_fail().await?.last_used_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_code_works_only_for_the_app_that_asked_and_can_prove_it(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let other = AppClient::factory().create().await?;
    let code = approve(&app, &user, &client).await;

    let wrong = VERIFIER.replace('d', "e");
    refused(
        &exchange(&app, &client, &code, &[("code_verifier", &wrong)]).await,
        "invalid_grant",
    );
    refused(
        &exchange(&app, &client, &code, &[("code_verifier", "short")]).await,
        "invalid_grant",
    );
    refused(
        &exchange(&app, &client, &code, &[("code_verifier", "")]).await,
        "invalid_request",
    );
    let elsewhere = [("redirect_uri", "https://partner.test/other")];
    refused(&exchange(&app, &client, &code, &elsewhere).await, "invalid_grant");
    refused(&exchange(&app, &other, &code, &[]).await, "invalid_grant");
    refused(&exchange(&app, &client, "made-up", &[]).await, "invalid_grant");
    refused(
        &exchange(&app, &client, &code, &[("client_id", "nobody")]).await,
        "invalid_client",
    );
    refused(
        &exchange(&app, &client, &code, &[("resource", "https://other.test")]).await,
        "invalid_target",
    );
    refused(
        &exchange(&app, &client, &code, &[("grant_type", "password")]).await,
        "unsupported_grant_type",
    );

    exchange(&app, &client, &code, &[]).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_code_expires_in_minutes(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let code = approve(&app, &user, &client).await;

    app.travel(6.minutes());

    refused(&exchange(&app, &client, &code, &[]).await, "invalid_grant");
    Ok(())
}

#[laravel::test]
async fn a_code_offered_twice_disconnects_the_app(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let code = approve(&app, &user, &client).await;
    let (access, _) = tokens(&exchange(&app, &client, &code, &[]).await.json());

    refused(&exchange(&app, &client, &code, &[]).await, "invalid_grant");

    use_mcp(&app, &access).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn a_refresh_token_replaces_itself_and_the_expired_access_token(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let (access, first) = connect(&app, &user, &client).await;

    app.travel(61.minutes());
    use_mcp(&app, &access).await.assert_unauthorized();

    let (access, second) = tokens(&refresh(&app, &client, &first).await.assert_ok().json());
    use_mcp(&app, &access).await.assert_ok();
    assert_ne!(first, second);

    refused(&refresh(&app, &client, &access).await, "invalid_grant");
    refused(&refresh(&app, &client, &first).await, "invalid_grant");
    // The old one came back, so the app was disconnected, the new tokens included.
    use_mcp(&app, &access).await.assert_unauthorized();
    refused(&refresh(&app, &client, &second).await, "invalid_grant");
    Ok(())
}

#[laravel::test]
async fn an_app_left_unused_for_a_month_must_ask_again(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let (_, token) = connect(&app, &user, &client).await;

    app.travel((31 * 24).hours());

    refused(&refresh(&app, &client, &token).await, "invalid_grant");
    approve(&app, &user, &client).await;
    assert_eq!(AppGrant::query().count().await?, 1, "the approval that ran out is gone");
    Ok(())
}

#[laravel::test]
async fn a_password_reset_disconnects_every_app(app: Application) -> laravel::Result<()> {
    let (user, client) = pair().await?;
    let (access, _) = connect(&app, &user, &client).await;
    let (other, _) = connect(&app, &User::factory().create().await?, &client).await;

    laravel::event::dispatch(PasswordNoLongerEnough { user }).await?;

    use_mcp(&app, &access).await.assert_unauthorized();
    use_mcp(&app, &other).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn an_api_token_still_opens_the_tools(app: Application) -> laravel::Result<()> {
    let token = ApiToken::factory().create().await?;

    use_mcp(&app, &token.plain_text()?).await.assert_ok();
    Ok(())
}
