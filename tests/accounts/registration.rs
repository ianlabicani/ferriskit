use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

const REGISTER: &str = "/register";

fn form(email: &str, confirmation: &str) -> [(&'static str, String); 4] {
    [
        ("name", "Ada Lovelace".to_string()),
        ("email", email.to_string()),
        ("password", "correct-horse".to_string()),
        ("password_confirmation", confirmation.to_string()),
    ]
}

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get(REGISTER).await.assert_inertia().component("Auth/Register");
}

#[laravel::test]
async fn signed_in_users_are_sent_away_from_registration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(REGISTER)
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test]
async fn a_new_user_registers_signs_in_and_is_asked_to_verify(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post(REGISTER)
        .form(form("  Ada@Example.COM ", "correct-horse"))
        .await;

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;
    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    assert!(user.email_verified_at.is_none());
    assert!(user.roles().get().await?.is_empty(), "a new account holds no role");
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ada@example.com"));
    Ok(())
}

#[laravel::test]
async fn a_taken_email_is_refused(app: Application) -> laravel::Result<()> {
    let taken = User::factory().create().await?;

    app.post(REGISTER)
        .from(REGISTER)
        .form(form(&taken.email.to_uppercase(), "correct-horse"))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn the_password_must_be_confirmed(app: Application) {
    app.post(REGISTER)
        .from(REGISTER)
        .form(form("ada@example.com", "something-else"))
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn registration_is_throttled(app: Application) {
    for _ in 0..5 {
        app.post(REGISTER).from(REGISTER).await;
    }

    app.post(REGISTER)
        .form(form("ada@example.com", "correct-horse"))
        .await
        .assert_status(429)
        .assert_guest();
}
