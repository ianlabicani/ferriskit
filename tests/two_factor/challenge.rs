//! Signing in to the site when two-factor is on.

use app::features::two_factor::{
    Authenticator, PassTwoFactorChallengeAction, ProvenPassword, TwoFactorAnswer, TwoFactorError,
};
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::{authenticator_of, code_in, code_now, log_in, protected_user, wrong_code};

const CHALLENGE: &str = "/two-factor-challenge";

async fn answer(app: &Application, after: &TestResponse, field: &str, value: &str) -> TestResponse {
    app.post(CHALLENGE)
        .from(CHALLENGE)
        .with_cookies_from(after)
        .form([(field, value)])
        .await
}

#[laravel::test]
async fn the_password_alone_does_not_sign_in(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;

    let asked = log_in(&app, &user).await;
    asked.assert_redirect_to(CHALLENGE).assert_guest();

    app.get(CHALLENGE)
        .with_cookies_from(&asked)
        .await
        .assert_inertia()
        .component("Auth/TwoFactorChallenge");
    app.get("/dashboard")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn the_right_code_signs_in_and_goes_where_the_user_was_going(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let sent = app.get("/settings/api-tokens").await;
    let asked = app
        .post("/login")
        .with_cookies_from(&sent)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_redirect_to("/settings/api-tokens")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn remember_me_survives_the_challenge(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let asked = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await;
    assert!(User::find_or_fail(user.id).await?.remember_token.is_none());

    answer(&app, &asked, "code", &code_now(&authenticator)).await;

    assert!(User::find_or_fail(user.id).await?.remember_token.is_some());
    Ok(())
}

#[laravel::test]
async fn a_wrong_code_signs_nobody_in_and_can_be_tried_again(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let asked = log_in(&app, &user).await;

    let refused = answer(&app, &asked, "code", &wrong_code(&authenticator)).await;
    refused.assert_redirect_back_with_errors(&["code"]).assert_guest();

    answer(&app, &refused, "code", &code_now(&authenticator))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn a_code_one_step_off_is_accepted_and_an_older_one_is_not(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let asked = log_in(&app, &user).await;

    answer(&app, &asked, "code", &code_in(&authenticator, -60))
        .await
        .assert_redirect_back_with_errors(&["code"]);
    answer(&app, &asked, "code", &code_in(&authenticator, -30))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn a_code_works_once(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let code = code_now(&authenticator);
    let first = log_in(&app, &user).await;
    answer(&app, &first, "code", &code).await.assert_authenticated_as(&user);

    let second = log_in(&app, &user).await;

    answer(&app, &second, "code", &code)
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn a_recovery_code_signs_in_once(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let first = log_in(&app, &user).await;
    answer(&app, &first, "recovery_code", "first-code")
        .await
        .assert_authenticated_as(&user);
    assert_eq!(authenticator_of(&user).await?.unwrap().recovery_codes_left(), 1);

    let second = log_in(&app, &user).await;

    answer(&app, &second, "recovery_code", "first-code")
        .await
        .assert_redirect_back_with_errors(&["recovery_code"])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn an_answer_is_required(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let asked = log_in(&app, &user).await;

    app.post(CHALLENGE)
        .from(CHALLENGE)
        .with_cookies_from(&asked)
        .await
        .assert_redirect_back_with_errors(&["code"]);
    Ok(())
}

/// Logging in again must not give a guesser five more tries.
#[laravel::test]
async fn an_account_gets_five_tries_a_minute_however_often_the_password_is_proven(
    app: Application,
) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    for _ in 0..5 {
        let asked = log_in(&app, &user).await;
        answer(&app, &asked, "code", &wrong_code(&authenticator)).await;
    }

    let asked = log_in(&app, &user).await;
    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_status(429)
        .assert_guest();
    Ok(())
}

/// Five a minute alone is seven thousand a day, which would guess a code within weeks.
#[laravel::test]
async fn an_account_gets_fifty_codes_a_day_and_its_owner_a_way_in(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    for _ in 0..50 {
        app.travel(12.seconds());
        let wrong = TwoFactorAnswer::Code(wrong_code(&authenticator));
        let refused = PassTwoFactorChallengeAction
            .handle(&ProvenPassword::of(&user)?, &wrong)
            .await;
        assert_eq!(
            refused
                .expect_err("a wrong code is refused")
                .downcast_ref::<TwoFactorError>(),
            Some(&TwoFactorError::CodeIsWrong)
        );
    }
    app.travel(1.minutes());

    let asked = log_in(&app, &user).await;
    let refused = answer(&app, &asked, "code", &code_now(&authenticator)).await;
    refused.assert_redirect_back_with_errors(&["code"]).assert_guest();
    answer(&app, &refused, "recovery_code", "first-code")
        .await
        .assert_authenticated_as(&user);

    app.travel(24.hours());
    let asked = log_in(&app, &user).await;
    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn the_challenge_ends_after_five_minutes(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let asked = log_in(&app, &user).await;

    app.travel(6.minutes());

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn without_a_proven_password_there_is_no_challenge(app: Application) {
    app.get(CHALLENGE).await.assert_redirect_to("/login");
    app.post(CHALLENGE)
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn setup_that_was_never_confirmed_does_not_ask_for_a_code(app: Application) -> laravel::Result<()> {
    let waiting = Authenticator::factory().waiting().create().await?;
    let user = User::find_or_fail(waiting.user_id).await?;

    log_in(&app, &user).await.assert_authenticated_as(&user);
    Ok(())
}

/// Whoever can read the user's email still needs their phone.
#[laravel::test]
async fn a_password_reset_asks_for_the_code_too(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (user, authenticator) = protected_user().await?;
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    let asked = app
        .post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await;
    asked.assert_redirect_to(CHALLENGE).assert_guest();

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

/// Someone who knew the old password must not finish signing in with it after the owner changed it.
#[laravel::test]
async fn a_challenge_ends_when_the_password_changes(app: Application) -> laravel::Result<()> {
    let (mut user, authenticator) = protected_user().await?;
    let asked = log_in(&app, &user).await;
    update!(user {
        password: laravel::hash::make("brand-new-secret").await?
    })
    .await?;

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

/// Whoever knows the password could otherwise keep the owner out by using up the tries.
#[laravel::test]
async fn wrong_codes_do_not_use_up_the_owners_recovery_codes(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let asked = log_in(&app, &user).await;
    for _ in 0..6 {
        answer(&app, &asked, "code", &wrong_code(&authenticator)).await;
        answer(&app, &asked, "recovery_code", "wrong-code").await;
    }

    answer(&app, &asked, "recovery_code", "first-code")
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

async fn reset_password(app: &Application, user: &User) -> TestResponse {
    let mail = mail::fake();
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
}

/// Whoever knew the old password may have used up the day's codes.
#[laravel::test]
async fn a_password_reset_gives_the_owner_their_codes_back(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    for _ in 0..50 {
        app.travel(12.seconds());
        let wrong = TwoFactorAnswer::Code(wrong_code(&authenticator));
        let refused = PassTwoFactorChallengeAction
            .handle(&ProvenPassword::of(&user)?, &wrong)
            .await;
        assert!(refused.is_err());
    }

    let asked = reset_password(&app, &user).await;

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn an_ended_challenge_does_not_use_up_the_owners_tries(app: Application) -> laravel::Result<()> {
    let (user, authenticator) = protected_user().await?;
    let stale = ProvenPassword::of(&user)?;
    let asked = reset_password(&app, &user).await;
    for _ in 0..6 {
        let wrong = TwoFactorAnswer::Code(wrong_code(&authenticator));
        assert!(PassTwoFactorChallengeAction.handle(&stale, &wrong).await?.is_none());
    }

    answer(&app, &asked, "code", &code_now(&authenticator))
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

/// Someone may have planted the cookie the owner logs in with.
#[laravel::test]
async fn a_cookie_from_before_the_password_does_not_hold_the_challenge(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let planted = app.get("/login").await;
    let asked = app
        .post("/login")
        .with_cookies_from(&planted)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.get(CHALLENGE).with_cookies_from(&asked).await.assert_ok();
    app.get(CHALLENGE)
        .with_cookies_from(&planted)
        .await
        .assert_redirect_to("/login");
    Ok(())
}
