use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

const NOTICE: &str = "/verify-email";

async fn link_for(app: &Application, user: &User) -> laravel::Result<String> {
    let mail = mail::fake();
    app.post(NOTICE).acting_as(user).await.assert_redirect();
    let emails = mail.queued::<VerificationEmail>();
    Ok(emails[0].mailable().url.clone())
}

#[laravel::test]
async fn the_notice_asks_an_unverified_user_to_check_their_inbox(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(NOTICE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Auth/VerifyEmail")
        .equals("email", user.email.as_str());
    Ok(())
}

#[laravel::test]
async fn a_verified_user_is_sent_on_from_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(NOTICE).acting_as(&user).await.assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test]
async fn a_new_link_is_queued_on_request(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post(NOTICE)
        .from(NOTICE)
        .acting_as(&user)
        .await
        .assert_redirect_to(NOTICE)
        .assert_session_has("status", "We have sent you a new verification link.");
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to(&user.email));
    Ok(())
}

#[laravel::test]
async fn a_verified_user_gets_no_new_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post(NOTICE).acting_as(&user).await.assert_redirect_to("/dashboard");
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn the_signed_link_verifies_the_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let link = link_for(&app, &user).await?;

    app.get(&link).acting_as(&user).await.assert_redirect_to("/dashboard");
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_tampered_link_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let link = link_for(&app, &user).await?;
    let tampered = link.replacen(
        &format!("/verify-email/{}/", user.id),
        &format!("/verify-email/{}/", laravel::str::uuid7()),
        1,
    );

    app.get(&tampered).acting_as(&user).await.assert_forbidden();
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());
    Ok(())
}

#[laravel::test]
async fn another_users_link_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let other = User::factory().unverified().create().await?;
    let link = link_for(&app, &user).await?;

    app.get(&link).acting_as(&other).await.assert_forbidden();
    assert!(User::find_or_fail(other.id).await?.email_verified_at.is_none());
    Ok(())
}

#[laravel::test]
async fn unverified_users_are_sent_to_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    for page in [
        "/dashboard",
        "/settings/roles",
        "/settings/users",
        "/settings/permissions",
    ] {
        app.get(page).acting_as(&user).await.assert_redirect_to(NOTICE);
    }
    Ok(())
}

/// The link proves only the address it was sent to, even when the email changes as it is opened.
#[laravel::test]
async fn an_old_link_never_verifies_a_new_address(app: Application) -> laravel::Result<()> {
    let loaded = User::factory().unverified().create().await?;
    let link = link_for(&app, &loaded).await?;
    let mut user = loaded.clone();
    laravel::model::update!(user {
        email: "not-mine@example.com"
    })
    .await?;

    app.get(&link).acting_as(&loaded).await.assert_forbidden();

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());
    Ok(())
}
