//! Signing up, in, and out over the JSON API, and resetting a password.

use app::features::accounts::ApiToken;
use app::models::User;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const LOGIN: &str = "/api/v1/login";
const USER: &str = "/api/v1/user";

async fn login(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post(LOGIN)
        .json(json!({ "email": email, "password": password, "device_name": "Phone" }))
        .await
}

fn bearer(response: &TestResponse) -> String {
    response.json()["token"].as_str().unwrap().to_string()
}

#[laravel::test]
async fn the_right_password_answers_with_a_token_that_works(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = login(&app, &user.email, "password").await;
    response.assert_created();

    app.get(USER)
        .token(bearer(&response))
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str())
        .assert_json_path("permissions", json!([]));
    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_refused_and_counted_with_the_web_logins(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        login(&app, &user.email, "wrong").await.assert_invalid(&["email"]);
    }

    login(&app, &user.email, "password").await.assert_status(429);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429);
    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_expired_token_does_not_stop_its_owner_logging_in(app: Application) -> laravel::Result<()> {
    let expired = ApiToken::factory().expired().create().await?;
    let user = User::find_or_fail(expired.user_id).await?;

    app.post(LOGIN)
        .token(expired.plain_text()?)
        .json(json!({ "email": user.email, "password": "password", "device_name": "Phone" }))
        .await
        .assert_created();
    Ok(())
}

#[laravel::test]
async fn logging_out_revokes_only_the_token_used(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = bearer(&login(&app, &user.email, "password").await);
    let laptop = bearer(&login(&app, &user.email, "password").await);

    app.delete("/api/v1/logout").token(&phone).await.assert_no_content();

    app.get(USER).token(&phone).await.assert_unauthorized();
    app.get(USER).token(&laptop).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn registering_creates_an_unverified_account_and_a_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/v1/register")
        .json(json!({
            "name": "Ada",
            "email": "ada@example.com",
            "password": "brand-new-secret",
            "password_confirmation": "brand-new-secret",
            "device_name": "Phone",
        }))
        .await;
    response.assert_created();

    app.get(USER)
        .token(bearer(&response))
        .await
        .assert_json_path("email", "ada@example.com")
        .assert_json_path("email_verified_at", json!(null));
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ada@example.com"));
    Ok(())
}

#[laravel::test]
async fn a_reset_password_revokes_every_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let token = bearer(&login(&app, &user.email, "password").await);

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": user.email }))
        .await
        .assert_status(202);
    let reset = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/api/v1/reset-password")
        .json(json!({
            "token": reset,
            "email": user.email,
            "password": "brand-new-secret",
            "password_confirmation": "brand-new-secret",
        }))
        .await
        .assert_ok();

    app.get(USER).token(&token).await.assert_unauthorized();
    login(&app, &user.email, "brand-new-secret").await.assert_created();
    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer(app: Application) {
    let mail = mail::fake();

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_status(202);
    mail.assert_nothing_sent();
}

#[laravel::test]
async fn an_unverified_user_can_ask_for_a_new_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let token = bearer(&login(&app, &user.email, "password").await);
    let mail = mail::fake();

    app.post("/api/v1/verify-email").token(&token).await.assert_status(202);

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to(&user.email));
    Ok(())
}
