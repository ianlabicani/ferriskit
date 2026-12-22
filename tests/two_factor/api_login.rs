//! Logging in to the API when two-factor is on.

use app::features::accounts::ApiToken;
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{code_now, protected_user, wrong_code};

const CHALLENGE: &str = "/api/v1/two-factor-challenge";

async fn log_in(app: &Application, user: &User) -> TestResponse {
    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password", "device_name": "Phone" }))
        .await
}

async fn challenge(app: &Application, user: &User) -> Value {
    log_in(app, user).await.json()["challenge_token"].clone()
}

async fn answer(app: &Application, challenge: &Value, field: &str, value: &str) -> TestResponse {
    app.post(CHALLENGE)
        .json(json!({ "challenge_token": challenge, field: value }))
        .await
}

#[laravel::test]
async fn the_password_earns_a_challenge_and_no_token(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;

    let response = log_in(&app, &user).await;

    response.assert_status(202);
    let fields: Vec<String> = response.json().as_object().unwrap().keys().cloned().collect();
    assert_eq!(fields, ["challenge_token", "expires_at"]);
    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn the_right_code_earns_a_token_named_for_the_device(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let challenge = challenge(&app, &user).await;

    let response = answer(&app, &challenge, "code", &code_now(&authenticator)).await;

    response.assert_created().assert_json_path("name", "Phone");
    app.get("/api/v1/user")
        .token(response.json()["token"].as_str().unwrap())
        .await
        .assert_json_path("email", user.email.as_str());
    Ok(())
}

#[laravel::test]
async fn a_challenge_is_completed_once(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let challenge = challenge(&app, &user).await;
    answer(&app, &challenge, "code", &code_now(&authenticator))
        .await
        .assert_created();

    answer(&app, &challenge, "recovery_code", "first-code")
        .await
        .assert_invalid(&["challenge_token"]);

    assert_eq!(ApiToken::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let first = challenge(&app, &user).await;
    answer(&app, &first, "recovery_code", "first-code")
        .await
        .assert_created();

    let second = challenge(&app, &user).await;

    answer(&app, &second, "recovery_code", "first-code")
        .await
        .assert_invalid(&["recovery_code"]);
    Ok(())
}

#[laravel::test]
async fn a_wrong_code_keeps_the_challenge_and_counts_with_the_web_ones(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let challenge = challenge(&app, &user).await;
    for _ in 0..5 {
        answer(&app, &challenge, "code", &wrong_code(&authenticator))
            .await
            .assert_invalid(&["code"]);
    }

    answer(&app, &challenge, "code", &code_now(&authenticator))
        .await
        .assert_status(429);
    let asked = crate::support::log_in(&app, &user).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&asked)
        .form([("code", code_now(&authenticator))])
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_challenge_ends_after_five_minutes(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let challenge = challenge(&app, &user).await;

    app.travel(6.minutes());

    answer(&app, &challenge, "code", &code_now(&authenticator))
        .await
        .assert_invalid(&["challenge_token"]);
    Ok(())
}

#[laravel::test]
async fn a_challenge_ends_when_the_password_changes(app: Application) -> laravel::Result<()> {
    let (mut user, authenticator) = protected_user().await?;
    let challenge = challenge(&app, &user).await;
    laravel::model::update!(user {
        password: laravel::hash::make("brand-new-secret").await?
    })
    .await?;

    answer(&app, &challenge, "code", &code_now(&authenticator))
        .await
        .assert_invalid(&["challenge_token"]);

    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}
