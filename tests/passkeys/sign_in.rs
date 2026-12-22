use app::features::passkeys::Passkey;
use app::features::two_factor::Authenticator;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::{begin_sign_in, recording, registered, send, sign_in};

#[laravel::test]
async fn a_passkey_signs_its_owner_in(app: Application) -> laravel::Result<()> {
    let (user, passkey) = registered(&app).await?;
    assert_eq!(passkey.last_used_at, None);

    let signed_in = sign_in(&app, "one", &recording().first).await?;

    signed_in
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    assert!(Passkey::find_or_fail(passkey.id).await?.last_used_at.is_some());
    Ok(())
}

#[laravel::test]
async fn it_is_both_factors_so_no_code_is_asked_for(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    create!(Authenticator::factory() { user_id: user.id }).await?;

    sign_in(&app, "one", &recording().first)
        .await?
        .assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test]
async fn one_ceremony_signs_in_once(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let recording = recording();
    sign_in(&app, "one", &recording.first).await?;

    let again = send(&app, "one", &recording.first).await;

    again.assert_redirect_back_with_errors(&["passkey"]);
    again.assert_invalid_messages(&[("passkey", "That took too long. Please try again.")]);
    Ok(())
}

#[laravel::test]
async fn a_wrong_answer_ends_the_ceremony_too(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let recording = recording();
    begin_sign_in("one", &recording.first).await?;

    send(&app, "one", &recording.second)
        .await
        .assert_invalid_messages(&[("passkey", "Your passkey could not be verified. Please try again.")]);
    send(&app, "one", &recording.first)
        .await
        .assert_invalid_messages(&[("passkey", "That took too long. Please try again.")])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn a_ceremony_ends_after_five_minutes(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let started = app.get("/passkeys/login").await;
    let id = started.json()["ceremony"].as_str().unwrap().to_string();

    app.travel(4.minutes());
    assert!(laravel::cache::has(&format!("passkey:sign-in:{id}")).await?);
    app.travel(61.seconds());
    assert!(!laravel::cache::has(&format!("passkey:sign-in:{id}")).await?);
    Ok(())
}

#[laravel::test]
async fn a_copied_device_is_refused(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let recording = recording();
    sign_in(&app, "one", &recording.second).await?;
    app.post("/logout").await;

    // The device counted to three; an answer that counted to two comes from a copy.
    let copy = sign_in(&app, "two", &recording.first).await?;

    copy.assert_redirect_back_with_errors(&["passkey"]);
    Ok(())
}

#[laravel::test]
async fn a_device_that_did_not_check_its_owner_is_refused(app: Application) -> laravel::Result<()> {
    registered(&app).await?;

    let refused = sign_in(&app, "one", &recording().unverified).await?;

    refused.assert_redirect_back_with_errors(&["passkey"]).assert_guest();
    Ok(())
}

#[laravel::test]
async fn a_changed_answer_is_refused(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let mut changed = recording().first;
    changed.answer["response"]["signature"] = recording().second.answer["response"]["signature"].clone();

    let refused = sign_in(&app, "one", &changed).await?;

    refused.assert_redirect_back_with_errors(&["passkey"]).assert_guest();
    Ok(())
}

#[laravel::test]
async fn an_answer_that_is_not_one_is_refused(app: Application) -> laravel::Result<()> {
    let mut nonsense = recording().first;
    nonsense.answer = serde_json::json!({ "id": 1 });

    let refused = sign_in(&app, "one", &nonsense).await?;

    refused.assert_invalid_messages(&[("passkey", "Your passkey could not be verified. Please try again.")]);
    Ok(())
}

#[laravel::test]
async fn a_removed_passkey_signs_nobody_in(app: Application) -> laravel::Result<()> {
    let (_, passkey) = registered(&app).await?;
    passkey.delete().await?;

    let refused = sign_in(&app, "one", &recording().first).await?;

    refused
        .assert_invalid_messages(&[("passkey", "This passkey is not registered here.")])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn a_password_reset_removes_the_owners_passkeys(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (user, _) = registered(&app).await?;
    let anothers = Passkey::factory().create().await?;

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
        .assert_redirect_to("/dashboard");
    app.post("/logout").await;

    sign_in(&app, "one", &recording().first)
        .await?
        .assert_invalid_messages(&[("passkey", "This passkey is not registered here.")])
        .assert_guest();
    assert!(Passkey::find(anothers.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn starting_asks_for_any_passkey_and_a_verified_owner(app: Application) {
    let started = app.get("/passkeys/login").await;

    started.assert_ok();
    let body: serde_json::Value = started.json();
    assert_eq!(body["options"]["rpId"], "localhost");
    assert_eq!(body["options"]["userVerification"], "required");
    assert_eq!(body["options"]["allowCredentials"], serde_json::json!([]));
}

#[laravel::test]
async fn tries_are_limited(app: Application) {
    for _ in 0..10 {
        app.get("/passkeys/login").await.assert_ok();
    }

    app.get("/passkeys/login").await.assert_status(429);
}

#[laravel::test]
async fn password_managers_are_told_where_passkeys_are_managed(app: Application) {
    let page = "http://localhost:8000/settings/passkeys";

    app.get("/.well-known/passkey-endpoints")
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "enroll": page, "manage": page }));
}
