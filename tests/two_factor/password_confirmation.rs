use app::models::User;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::confirmed;

const PAGE: &str = "/settings/two-factor";
const CONFIRM: &str = "/confirm-password";

#[laravel::test]
async fn the_password_is_asked_for_first_and_leads_back(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let sent = app.get(PAGE).acting_as(&user).await;
    sent.assert_redirect_to(CONFIRM);
    app.get(CONFIRM)
        .acting_as(&user)
        .with_cookies_from(&sent)
        .await
        .assert_inertia()
        .component("Auth/ConfirmPassword");

    let confirmed = app
        .post(CONFIRM)
        .acting_as(&user)
        .with_cookies_from(&sent)
        .form([("password", "password")])
        .await;
    confirmed.assert_redirect_to(PAGE);
    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_wrong_password_confirms_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let refused = app
        .post(CONFIRM)
        .from(CONFIRM)
        .acting_as(&user)
        .form([("password", "wrong")])
        .await;

    refused.assert_redirect_back_with_errors(&["password"]);
    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to(CONFIRM);
    Ok(())
}

#[laravel::test]
async fn a_confirmation_lasts_three_hours(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut session = confirmed(&app, &user).await;

    // Visits in between, because an unused session ends sooner than the confirmation.
    for minutes in [100, 79] {
        app.travel(minutes.minutes());
        session = app.get(PAGE).acting_as(&user).with_cookies_from(&session).await;
        session.assert_ok();
    }

    app.travel(2.minutes());
    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to(CONFIRM);
    Ok(())
}

#[laravel::test]
async fn a_confirmation_belongs_to_the_user_who_gave_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let confirmed = confirmed(&app, &user).await;

    app.get(PAGE)
        .with_cookies_from(&confirmed)
        .acting_as(&other)
        .await
        .assert_redirect_to(CONFIRM);
    Ok(())
}

#[laravel::test]
async fn every_change_needs_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(PAGE).acting_as(&user).await.assert_redirect_to(CONFIRM);
    app.put(PAGE).acting_as(&user).await.assert_redirect_to(CONFIRM);
    app.delete(PAGE).acting_as(&user).await.assert_redirect_to(CONFIRM);
    app.post("/settings/recovery-codes")
        .acting_as(&user)
        .await
        .assert_redirect_to(CONFIRM);
    Ok(())
}

#[laravel::test]
async fn guesses_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for _ in 0..6 {
        app.post(CONFIRM).acting_as(&user).form([("password", "wrong")]).await;
    }

    app.post(CONFIRM)
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_status(429);
    Ok(())
}
