use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

const FORGOT: &str = "/forgot-password";
const STATUS: &str = "If that email has an account, we have sent it a reset link.";

async fn token_for(app: &Application, user: &User) -> String {
    let mail = mail::fake();
    app.post(FORGOT)
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();
    mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone()
}

async fn has_password(user: &User, password: &str) -> laravel::Result<bool> {
    let user = User::find_or_fail(user.id).await?;
    Ok(laravel::hash::check(password, user.password.as_str()).await)
}

#[laravel::test]
async fn the_forgot_password_page_renders(app: Application) {
    app.get(FORGOT).await.assert_inertia().component("Auth/ForgotPassword");
}

#[laravel::test]
async fn a_reset_link_is_queued_for_a_known_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post(FORGOT)
        .from(FORGOT)
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to(FORGOT)
        .assert_session_has("status", STATUS);
    mail.assert_queued_where::<ResetPasswordEmail>(|queued| queued.has_to(&user.email));
    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_mail(app: Application) {
    let mail = mail::fake();

    app.post(FORGOT)
        .from(FORGOT)
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect_to(FORGOT)
        .assert_session_has("status", STATUS);
    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_reset_page_carries_the_email_but_not_the_token(app: Application) {
    app.get("/reset-password/abc123?email=ada%40example.com")
        .await
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("email", "ada@example.com")
        .missing("token");
}

#[laravel::test]
async fn a_valid_token_resets_the_password_and_signs_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&app, &user).await;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    assert!(has_password(&user, "brand-new-secret").await?);
    assert!(
        !has_password(&user, "password").await?,
        "the old password stops working"
    );
    Ok(())
}

#[laravel::test]
async fn an_invalid_token_is_refused_on_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .from("/reset-password/wrong")
        .form([
            ("token", "wrong"),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    assert!(has_password(&user, "password").await?);
    Ok(())
}

#[laravel::test]
async fn reset_links_are_throttled(app: Application) {
    for _ in 0..5 {
        app.post(FORGOT).from(FORGOT).await;
    }

    app.post(FORGOT)
        .form([("email", "ada@example.com")])
        .await
        .assert_status(429);
}
