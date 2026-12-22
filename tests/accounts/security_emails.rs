//! The owner hears of every change to how their account is signed in to.

use app::features::access_control::Actor;
use app::features::accounts::UpdateProfileAction;
use app::features::connected_apps::{AppClient, ApproveAppAction};
use app::features::two_factor::RegenerateRecoveryCodesAction;
use app::features::two_factor::{
    Authenticator, PassTwoFactorChallengeAction, ProvenPassword, TurnOffTwoFactorAction, TwoFactorAnswer,
};
use app::mail::{SecurityAlert, SecurityChange};
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail::{self, MailFake};
use laravel::testing::prelude::*;

fn told(mail: &MailFake, to: &str) -> Vec<SecurityChange> {
    mail.queued::<SecurityAlert>()
        .iter()
        .filter(|queued| queued.has_to(to))
        .map(|queued| queued.mailable().change.clone())
        .collect()
}

#[laravel::test]
async fn a_changed_email_is_told_to_the_old_address(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let old = user.email.clone();
    let actor = Actor::trusted(user);

    UpdateProfileAction.handle(&actor, "Ada", Some(&old)).await?;
    assert!(told(&mail, &old).is_empty(), "a rename is not news");
    UpdateProfileAction
        .handle(&actor, "Ada", Some("new@example.com"))
        .await?;

    assert_eq!(told(&mail, &old), [SecurityChange::EmailChanged]);
    assert!(told(&mail, "new@example.com").is_empty());
    Ok(())
}

#[laravel::test]
async fn an_address_nobody_verified_is_told_nothing(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    UpdateProfileAction
        .handle(&Actor::trusted(user), "Ada", Some("new@example.com"))
        .await?;

    mail.assert_queued_times::<SecurityAlert>(0);
    Ok(())
}

#[laravel::test]
async fn a_changed_or_reset_password_is_told(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.put("/settings/password")
        .from("/settings/password")
        .with_cookies_from(&session)
        .form([
            ("current_password", "password"),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
        .assert_redirect_back_without_errors();
    app.post("/api/v1/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await;
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/api/v1/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email,
            "password": "another-new-secret",
            "password_confirmation": "another-new-secret",
        }))
        .await
        .assert_ok();

    assert_eq!(
        told(&mail, &user.email),
        [SecurityChange::PasswordChanged, SecurityChange::PasswordReset]
    );
    Ok(())
}

#[laravel::test]
async fn an_api_token_made_on_the_site_is_told(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let session = app
        .post("/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await;

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("name", "Deploy script")])
        .await;

    let name = "Deploy script".to_string();
    assert_eq!(told(&mail, &user.email), [SecurityChange::ApiTokenCreated { name }]);
    Ok(())
}

#[laravel::test]
async fn a_connected_app_is_told(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;
    let address = client.redirect_uris[0].clone();

    ApproveAppAction
        .handle(&Actor::trusted(user.clone()), client.id, &address, "challenge")
        .await?
        .unwrap();

    let name = client.name.clone();
    assert_eq!(told(&mail, &user.email), [SecurityChange::AppConnected { name }]);
    Ok(())
}

#[laravel::test]
async fn recovery_codes_and_turning_two_factor_off_are_told(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::find_or_fail(Authenticator::factory().create().await?.user_id).await?;
    let actor = Actor::trusted(user.clone());

    let answer = TwoFactorAnswer::RecoveryCode("first-code".into());
    PassTwoFactorChallengeAction
        .handle(&ProvenPassword::of(&user)?, &answer)
        .await?;
    RegenerateRecoveryCodesAction.handle(&actor).await?;
    TurnOffTwoFactorAction.handle(&actor).await?;
    // Nothing was on any more.
    TurnOffTwoFactorAction.handle(&actor).await?;

    let told = told(&mail, &user.email);
    assert!(matches!(told[0], SecurityChange::RecoveryCodeUsed { .. }), "{told:?}");
    assert_eq!(
        told[1..],
        [SecurityChange::RecoveryCodesReplaced, SecurityChange::TwoFactorOff]
    );
    Ok(())
}

#[laravel::test]
async fn the_email_offers_a_reset_except_to_an_address_that_lost_the_account(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        let name = "<b>Mine</b>".to_string();
        let added = mail::render(SecurityAlert {
            change: SecurityChange::PasskeyAdded { name },
        })?;
        let html = added.html().unwrap().replace("&#x2f;", "/");
        assert!(
            html.contains("A passkey was added") && html.contains("http://localhost:8000/forgot-password"),
            "{html}"
        );
        assert!(!html.contains("<b>Mine"), "a name is text");

        let moved = mail::render(SecurityAlert {
            change: SecurityChange::EmailChanged,
        })?;
        let html = moved.html().unwrap();
        assert!(
            html.contains("reply to this email") && !html.contains("forgot-password"),
            "{html}"
        );
        Ok(())
    })
    .await
}

/// A reset asks for the code, which only whoever turned two-factor on may have.
#[laravel::test]
async fn news_a_reset_cannot_undo_asks_for_a_reply(_app: Application) -> laravel::Result<()> {
    for (change, resets) in [
        (SecurityChange::TwoFactorOn, false),
        (SecurityChange::EmailChanged, false),
        (SecurityChange::PasswordChanged, true),
    ] {
        let email = laravel::mail::render(SecurityAlert { change: change.clone() })?;
        let html = email.html().unwrap_or_default().to_string();

        assert_eq!(html.contains("/forgot-password"), resets, "{change:?}");
        assert_eq!(html.contains("reply to this email"), !resets, "{change:?}");
    }
    Ok(())
}
