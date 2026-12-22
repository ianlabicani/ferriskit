use app::features::passkeys::Passkey;
use app::features::two_factor::{Authenticator, Totp};
use app::mail::{SecurityAlert, SecurityChange};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{begin_registration, confirmed, owner, recording, registered, registration_form, sign_in};

const PAGE: &str = "/settings/passkeys";

#[laravel::test]
async fn guests_log_in_first(app: Application) {
    app.get(PAGE).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_user_sees_only_their_own_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Passkey::factory() { user_id: user.id, name: "My phone" }).await?;
    Passkey::factory().create().await?;
    let session = confirmed(&app, &user).await;

    let response = app.get(PAGE).acting_as(&user).with_cookies_from(&session).await;
    let page = response.assert_inertia();
    page.component("Settings/Passkeys");

    insta::assert_json_snapshot!(page.page().props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".auth.user.email" => "[email]",
        ".passkeys[].id" => "[id]",
        ".passkeys[].createdAt" => "[time]",
    });
    Ok(())
}

#[laravel::test]
async fn a_user_removes_a_passkey_and_hears_of_adding_and_removing_it(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let (user, passkey) = registered(&app).await?;
    let session = confirmed(&app, &user).await;

    app.delete(format!("{PAGE}/{}", passkey.id))
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to(PAGE);

    assert_eq!(Passkey::query().count().await?, 0);
    let told: Vec<_> = mail
        .queued::<SecurityAlert>()
        .iter()
        .map(|told| told.mailable().change.clone())
        .collect();
    let name = passkey.name;
    assert_eq!(
        told,
        [
            SecurityChange::PasskeyAdded { name: name.clone() },
            SecurityChange::PasskeyRemoved { name }
        ]
    );
    Ok(())
}

#[laravel::test]
async fn another_users_passkey_looks_missing(app: Application) -> laravel::Result<()> {
    let passkey = Passkey::factory().create().await?;
    let user = User::factory().create().await?;
    let session = confirmed(&app, &user).await;

    app.delete(format!("{PAGE}/{}", passkey.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_not_found();

    assert_eq!(Passkey::query().count().await?, 1);
    Ok(())
}

/// Such as a stolen laptop's, which the owner removes from another device.
#[laravel::test]
async fn removing_a_passkey_signs_out_the_browsers_it_signed_in(app: Application) -> laravel::Result<()> {
    let (user, passkey) = registered(&app).await?;
    let laptop = sign_in(&app, "one", &recording().first).await?;
    app.get("/dashboard").with_cookies_from(&laptop).await.assert_ok();
    let session = confirmed(&app, &user).await;

    app.delete(format!("{PAGE}/{}", passkey.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await;

    app.get("/dashboard")
        .with_cookies_from(&laptop)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn removing_the_passkey_that_opened_this_browser_keeps_it_signed_in(app: Application) -> laravel::Result<()> {
    let (_, passkey) = registered(&app).await?;
    let signed_in = sign_in(&app, "one", &recording().first).await?;
    let confirmed = app
        .post("/confirm-password")
        .with_cookies_from(&signed_in)
        .form([("password", "password")])
        .await;

    let removed = app
        .delete(format!("{PAGE}/{}", passkey.id))
        .from(PAGE)
        .with_cookies_from(&confirmed)
        .await;

    assert_eq!(Passkey::query().count().await?, 0);
    app.get("/dashboard").with_cookies_from(&removed).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn an_account_holds_twenty_passkeys(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    for _ in 0..20 {
        create!(Passkey::factory() { user_id: user.id }).await?;
    }
    let session = confirmed(&app, &user).await;
    begin_registration("new", &user).await?;

    app.get("/settings/passkeys/create")
        .acting_as(&user)
        .with_cookies_from(&session)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable();
    app.post(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form(registration_form("new"))
        .await
        .assert_invalid_messages(&[("passkey", "You already have 20 passkeys. Remove one to add another.")]);
    assert_eq!(Passkey::query().count().await?, 20);
    Ok(())
}

/// It removes every passkey, this browser's own included.
#[laravel::test]
async fn turning_two_factor_on_keeps_a_browser_a_passkey_signed_in(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let signed_in = sign_in(&app, "one", &recording().first).await?;
    let confirmed = app
        .post("/confirm-password")
        .with_cookies_from(&signed_in)
        .form([("password", "password")])
        .await;
    let started = app.post("/settings/two-factor").with_cookies_from(&confirmed).await;
    let authenticator = Authenticator::query().first_or_fail().await?;
    let code = Totp::new(&authenticator.secret).code_at(laravel::now().timestamp().as_second());

    let on = app
        .put("/settings/two-factor")
        .with_cookies_from(&started)
        .form([("code", code), ("password", "password".to_string())])
        .await;

    assert_eq!(Passkey::query().count().await?, 0);
    app.get("/dashboard").with_cookies_from(&on).await.assert_ok();
    Ok(())
}
