use app::features::access_control::Actor;
use app::features::accounts::ApiToken;
use app::features::connected_apps::AppGrant;
use app::features::passkeys::Passkey;
use app::features::two_factor::{Authenticator, StartTwoFactorAction, TwoFactorError};
use app::mail::{SecurityAlert, SecurityChange};
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{authenticator_of, code_now, confirmed, log_in, protected_user, started, wrong_code};

const PAGE: &str = "/settings/two-factor";

#[laravel::test]
async fn guests_and_unverified_users_are_kept_out(app: Application) -> laravel::Result<()> {
    app.get(PAGE).await.assert_redirect_to("/login");

    let unverified = User::factory().unverified().create().await?;
    app.get(PAGE)
        .acting_as(&unverified)
        .await
        .assert_redirect_to("/verify-email");
    Ok(())
}

#[laravel::test]
async fn the_page_shows_what_to_scan_until_the_app_is_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let session = confirmed(&app, &user).await;

    app.post(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await;

    let authenticator = authenticator_of(&user).await?.unwrap();
    assert!(!authenticator.is_on());
    assert_eq!(authenticator.secret.len(), 32);
    let page = app
        .get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia();
    let page = page.page();
    insta::assert_json_snapshot!(page.props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".setup.qrCode" => "[svg]",
        ".setup.key" => "[key]",
    });
    assert_eq!(page.props["setup"]["key"], authenticator.secret.as_str());
    assert!(page.props["setup"]["qrCode"].as_str().unwrap().contains("<svg"));
    Ok(())
}

#[laravel::test]
async fn the_right_code_turns_it_on_and_shows_the_recovery_codes_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (session, waiting) = started(&app, &user).await?;

    let turned_on = app
        .put(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("code", code_now(&waiting)), ("password", "password".to_string())])
        .await;
    turned_on.assert_redirect_back_without_errors();

    let authenticator = authenticator_of(&user).await?.unwrap();
    assert!(authenticator.is_on());
    let codes = authenticator.recovery_codes.as_ref().unwrap();
    assert_eq!(codes.len(), 8);
    let page = app
        .get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&turned_on)
        .await
        .assert_inertia();
    let page = page.page();
    assert_eq!(page.flash["newRecoveryCodes"]["codes"], serde_json::json!(**codes));
    assert_eq!(page.props["setup"], serde_json::Value::Null);
    let again = app
        .get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&turned_on)
        .await
        .assert_inertia();
    let again = again.page();
    assert!(!serde_json::to_string(&again.props).unwrap().contains(&codes[0]));
    Ok(())
}

#[laravel::test]
async fn a_wrong_code_leaves_it_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (session, waiting) = started(&app, &user).await?;

    app.put(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("code", wrong_code(&waiting)), ("password", "password".to_string())])
        .await
        .assert_redirect_back_with_errors(&["code"]);

    assert!(!authenticator_of(&user).await?.unwrap().is_on());
    Ok(())
}

/// Otherwise a stolen session could swap the owner's phone for its own.
#[laravel::test]
async fn starting_again_never_replaces_an_authenticator_that_is_on(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        let (user, authenticator) = protected_user().await?;

        let refused = StartTwoFactorAction.handle(&Actor::trusted(user.clone())).await;

        let error = refused.unwrap_err();
        assert_eq!(error.downcast_ref::<TwoFactorError>(), Some(&TwoFactorError::AlreadyOn));
        let kept = authenticator_of(&user).await?.unwrap();
        assert_eq!(kept.id, authenticator.id);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn starting_again_replaces_a_setup_nobody_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (session, waiting) = started(&app, &user).await?;

    app.post(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await;

    assert_ne!(authenticator_of(&user).await?.unwrap().id, waiting.id);
    Ok(())
}

#[laravel::test]
async fn new_recovery_codes_replace_the_old_ones(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let session = confirmed(&app, &user).await;

    app.post("/settings/recovery-codes")
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_back_without_errors();

    let authenticator = authenticator_of(&user).await?.unwrap();
    assert_eq!(authenticator.recovery_codes_left(), 8);
    assert!(
        !authenticator
            .recovery_codes
            .unwrap()
            .contains(&"first-code".to_string())
    );
    Ok(())
}

#[laravel::test]
async fn recovery_codes_need_two_factor_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = confirmed(&app, &user).await;

    app.post("/settings/recovery-codes")
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_back_with_errors(&["two_factor"]);
    Ok(())
}

#[laravel::test]
async fn turning_it_off_forgets_the_authenticator(app: Application) -> laravel::Result<()> {
    let (user, _) = protected_user().await?;
    let (_, others) = protected_user().await?;
    let session = confirmed(&app, &user).await;

    app.delete(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_back_without_errors();

    assert!(authenticator_of(&user).await?.is_none());
    assert!(Authenticator::find(others.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_database_holds_neither_the_secret_nor_the_recovery_codes(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        let (_, authenticator) = protected_user().await?;

        let stored: Option<String> = db::query!("SELECT secret || recovery_codes FROM authenticators")
            .scalar()
            .await?;

        let stored = stored.unwrap();
        assert!(!stored.contains(authenticator.secret.as_str()));
        assert!(!stored.contains("first-code"));
        Ok(())
    })
    .await
}

/// Whoever got in with the password alone must not stay in.
#[laravel::test]
async fn turning_it_on_ends_every_other_way_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(ApiToken::factory() { user_id: user.id }).await?;
    create!(AppGrant::factory() { user_id: user.id }).await?;
    create!(Passkey::factory() { user_id: user.id }).await?;
    let others = (ApiToken::factory().create().await?, AppGrant::factory().create().await?);
    let mail = laravel::mail::fake();
    let elsewhere = log_in(&app, &user).await;
    let here = log_in(&app, &user).await;
    let here = app
        .post("/confirm-password")
        .with_cookies_from(&here)
        .form([("password", "password")])
        .await;
    let here = app.post(PAGE).from(PAGE).with_cookies_from(&here).await;
    let waiting = authenticator_of(&user).await?.unwrap();

    let turned_on = app
        .put(PAGE)
        .from(PAGE)
        .with_cookies_from(&here)
        .form([("code", code_now(&waiting)), ("password", "password".to_string())])
        .await;
    turned_on.assert_redirect_back_without_errors();
    let told = mail.queued::<SecurityAlert>();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].mailable().change, SecurityChange::TwoFactorOn);

    app.get("/dashboard")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");
    app.get("/dashboard").with_cookies_from(&turned_on).await.assert_ok();
    let tokens = ApiToken::query().get().await?;
    assert_eq!(tokens.iter().map(|token| token.id).collect::<Vec<_>>(), [others.0.id]);
    assert_eq!(Passkey::query().count().await?, 0);
    let grants = AppGrant::query().get().await?;
    assert_eq!(grants.iter().map(|grant| grant.id).collect::<Vec<_>>(), [others.1.id]);
    Ok(())
}

#[laravel::test]
async fn turning_it_on_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (session, waiting) = started(&app, &user).await?;

    app.put(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("code", code_now(&waiting)), ("password", "wrong".to_string())])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(!authenticator_of(&user).await?.unwrap().is_on());
    Ok(())
}

/// Whoever knows the password could start a setup, keep its key, and leave it for the owner to finish.
#[laravel::test]
async fn a_setup_started_in_another_browser_is_neither_shown_nor_finished(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, planted) = started(&app, &user).await?;
    let here = confirmed(&app, &user).await;

    let page = app.get(PAGE).acting_as(&user).with_cookies_from(&here).await;
    let page = page.assert_inertia();
    assert_eq!(page.page().props["setup"], serde_json::Value::Null);
    app.put(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&here)
        .form([("code", code_now(&planted)), ("password", "password".to_string())])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    assert!(!authenticator_of(&user).await?.unwrap().is_on());

    let (_, own) = started(&app, &user).await?;
    assert_ne!(own.secret, planted.secret);
    Ok(())
}

/// It would put the old password back, and lock the owner out behind the intruder's app.
#[laravel::test]
async fn it_does_not_turn_on_when_the_password_was_reset_meanwhile(app: Application) -> laravel::Result<()> {
    let checked = User::factory().create().await?;
    let (session, waiting) = started(&app, &checked).await?;
    let mut user = checked.clone();
    laravel::model::update!(user {
        password: laravel::hash::make("the-owners-choice").await?
    })
    .await?;

    app.put("/settings/two-factor")
        .from("/settings/two-factor")
        .acting_as(&checked)
        .with_cookies_from(&session)
        .form([("code", code_now(&waiting)), ("password", "password".to_string())])
        .await
        .assert_unauthorized();

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("the-owners-choice", user.password.as_str()).await);
    assert!(!authenticator_of(&user).await?.unwrap().is_on());
    Ok(())
}
