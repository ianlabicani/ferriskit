use app::features::passkeys::Passkey;
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{begin_registration, confirmed, owner, registered, registration_form};

const PAGE: &str = "/settings/passkeys";

#[laravel::test]
async fn a_passkey_is_kept_under_the_name_given(app: Application) -> laravel::Result<()> {
    let (user, passkey) = registered(&app).await?;

    assert_eq!(passkey.user_id, user.id);
    assert_eq!(passkey.name, "My laptop");
    Ok(())
}

#[laravel::test]
async fn a_name_is_required(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    begin_registration("new", &user).await?;
    let session = confirmed(&app, &user).await;
    let [_, ceremony, credential] = registration_form("new");

    let refused = app
        .post(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("name", String::new()), ceremony, credential])
        .await;

    refused.assert_redirect_back_with_errors(&["name"]);
    Ok(())
}

#[laravel::test]
async fn the_same_passkey_is_not_added_twice(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    begin_registration("again", &user).await?;
    let session = confirmed(&app, &user).await;

    let refused = app
        .post(PAGE)
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form(registration_form("again"))
        .await;

    refused.assert_invalid_messages(&[("passkey", "This passkey is already registered.")]);
    assert_eq!(Passkey::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn one_users_ceremony_is_not_finished_by_another(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = confirmed(&app, &user).await;
    let started = app
        .get("/settings/passkeys/create")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await;
    let ceremony = started.json()["ceremony"].as_str().unwrap().to_string();
    let other = User::factory().create().await?;
    let theirs = confirmed(&app, &other).await;

    // Anyone else is told it does not exist; its owner, that this answer is no answer to it.
    for (user, session, message) in [
        (&other, &theirs, "That took too long. Please try again."),
        (&user, &session, "Your passkey could not be verified. Please try again."),
    ] {
        app.post(PAGE)
            .from(PAGE)
            .acting_as(user)
            .with_cookies_from(session)
            .form([("name", "Laptop"), ("ceremony", &ceremony), ("credential", "{}")])
            .await
            .assert_invalid_messages(&[("passkey", message)]);
    }
    Ok(())
}

#[laravel::test]
async fn the_device_is_asked_to_keep_the_account_and_told_what_it_has(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    let session = confirmed(&app, &user).await;

    let started = app
        .get("/settings/passkeys/create")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await;

    let body: Value = started.json();
    let options = &body["options"];
    assert_eq!(options["authenticatorSelection"]["residentKey"], "required");
    assert_eq!(options["authenticatorSelection"]["userVerification"], "required");
    assert_eq!(options["user"]["name"], user.email.as_str());
    assert_eq!(options["excludeCredentials"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[laravel::test]
async fn nothing_is_added_before_the_password_is_confirmed(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    begin_registration("new", &user).await?;

    app.post(PAGE)
        .acting_as(&user)
        .form(registration_form("new"))
        .await
        .assert_redirect_to("/confirm-password");

    assert_eq!(Passkey::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_passkey_is_refused_when_the_password_changed_meanwhile(_app: Application) -> laravel::Result<()> {
    let checked = owner().await?;
    begin_registration("new", &checked).await?;
    let mut user = checked.clone();
    laravel::model::update!(user {
        password: laravel::hash::make("brand-new-secret").await?
    })
    .await?;
    let [(_, name), (_, ceremony), (_, credential)] = registration_form("new");

    let refused = app::features::passkeys::RegisterPasskeyAction
        .handle(
            &app::features::access_control::Actor::trusted(checked),
            &ceremony,
            &name,
            &credential,
        )
        .await;

    assert!(refused.is_err());
    assert_eq!(Passkey::query().count().await?, 0);
    Ok(())
}
