//! What a bearer token is worth, and managing tokens over the JSON API.

use app::features::accounts::{ApiToken, CreateApiTokenAction};
use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

const TOKENS: &str = "/api/v1/tokens";
const USER: &str = "/api/v1/user";

async fn token_of(user: &User, name: &str) -> laravel::Result<ApiToken> {
    create!(ApiToken::factory() {
        user_id: user.id,
        name,
    })
    .await
}

#[laravel::test]
async fn a_missing_made_up_or_expired_token_is_a_401(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let good = token_of(&user, "Phone").await?.plain_text()?;
    let expired = ApiToken::factory().expired().create().await?;

    app.get(USER).await.assert_unauthorized();
    app.get(USER).token("made-up").await.assert_unauthorized();
    app.get(USER).token(expired.plain_text()?).await.assert_unauthorized();
    app.get(USER)
        .token(format!("{}x", &good[..good.len() - 1]))
        .await
        .assert_unauthorized();
    app.get(USER).token(&good).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn an_id_or_another_encrypted_value_is_not_a_token(app: Application) -> laravel::Result<()> {
    let token = ApiToken::factory().create().await?;

    for forged in [
        token.id.to_string(),
        laravel::crypt::encrypt_string(&token.id.to_string())?,
        laravel::crypt::encrypt(token.id)?,
    ] {
        app.get(USER).token(forged).await.assert_unauthorized();
    }
    Ok(())
}

#[laravel::test]
async fn using_a_token_is_recorded_at_most_once_a_minute(app: Application) -> laravel::Result<()> {
    let token = ApiToken::factory().create().await?;
    let bearer = token.plain_text()?;

    app.get(USER).token(&bearer).await.assert_ok();
    let first = ApiToken::find_or_fail(token.id).await?.last_used_at;
    assert!(first.is_some());

    app.get(USER).token(&bearer).await.assert_ok();
    assert_eq!(ApiToken::find_or_fail(token.id).await?.last_used_at, first);

    app.travel(2.minutes());
    app.get(USER).token(&bearer).await.assert_ok();
    assert!(ApiToken::find_or_fail(token.id).await?.last_used_at > first);
    Ok(())
}

#[laravel::test]
async fn the_list_holds_only_the_users_working_tokens_and_no_secret(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_of(&user, "Phone").await?;
    ApiToken::factory().create().await?;
    create!(ApiToken::factory().expired() { user_id: user.id }).await?;

    let body: serde_json::Value = app.get(TOKENS).token(token.plain_text()?).await.assert_ok().json();

    let rows = body["data"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], "Phone");
    assert!(rows[0].get("token").is_none());
    Ok(())
}

#[laravel::test]
async fn a_token_cannot_make_another_but_can_revoke_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = token_of(&user, "Phone").await?.plain_text()?;
    let other = token_of(&user, "Laptop").await?;

    app.post(TOKENS)
        .token(&bearer)
        .json(json!({ "name": "Kept by a thief" }))
        .await
        .assert_status(405);
    assert_eq!(ApiToken::query().count().await?, 2);

    app.delete(format!("{TOKENS}/{}", other.id))
        .token(&bearer)
        .await
        .assert_no_content();
    app.get(USER).token(other.plain_text()?).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn a_login_whose_password_changed_meanwhile_gets_no_token(_app: Application) -> laravel::Result<()> {
    let checked = User::factory().create().await?;
    let mut user = checked.clone();
    update!(user {
        password: laravel::hash::make("brand-new-secret").await?
    })
    .await?;

    assert!(CreateApiTokenAction.handle(&checked, "Thief").await.is_err());
    assert_eq!(ApiToken::query().count().await?, 0);
    CreateApiTokenAction.handle(&user, "Phone").await?;
    Ok(())
}

#[laravel::test]
async fn a_new_token_beyond_fifty_replaces_the_oldest(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let oldest = token_of(&user, "Oldest").await?;
    app.travel(1.minutes());
    for _ in 0..49 {
        token_of(&user, "Phone").await?;
    }
    let theirs = ApiToken::factory().create().await?;

    CreateApiTokenAction.handle(&user, "New").await?;

    assert_eq!(
        ApiToken::query().filter(ApiToken::user_id.eq(user.id)).count().await?,
        50
    );
    assert!(ApiToken::find(oldest.id).await?.is_none());
    assert!(ApiToken::find(theirs.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn another_users_token_looks_missing(app: Application) -> laravel::Result<()> {
    let bearer = ApiToken::factory().create().await?.plain_text()?;
    let theirs = ApiToken::factory().create().await?;

    app.delete(format!("{TOKENS}/{}", theirs.id))
        .token(&bearer)
        .await
        .assert_not_found();
    assert!(ApiToken::find(theirs.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn expired_tokens_are_cleared_away(_app: Application) -> laravel::Result<()> {
    let expired = ApiToken::factory().expired().create().await?;
    let working = ApiToken::factory().create().await?;

    app::features::accounts::DeleteExpiredApiTokensAction.handle().await?;

    assert!(ApiToken::find(expired.id).await?.is_none());
    assert!(ApiToken::find(working.id).await?.is_some());
    Ok(())
}
