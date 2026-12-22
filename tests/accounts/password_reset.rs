use app::features::accounts::ApiToken;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::auth::events::EmailVerified;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{db, event, mail};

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

async fn reset(app: &Application, user: &User, token: &str) -> laravel::testing::TestResponse {
    app.post("/reset-password")
        .form([
            ("token", token),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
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

    reset(&app, &user, &token)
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

#[laravel::test]
async fn a_reset_verifies_the_address_its_link_was_sent_to(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let user = User::factory().unverified().create().await?;
    let token = token_for(&app, &user).await;

    reset(&app, &user, &token).await.assert_redirect_to("/dashboard");

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    events.assert_dispatched_times::<EmailVerified<User>>(1);
    Ok(())
}

#[laravel::test]
async fn a_reset_keeps_the_original_verification_time(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let user = User::factory().create().await?;
    let verified_at = User::find_or_fail(user.id).await?.email_verified_at;
    let token = token_for(&app, &user).await;

    reset(&app, &user, &token).await.assert_redirect_to("/dashboard");

    assert_eq!(User::find_or_fail(user.id).await?.email_verified_at, verified_at);
    events.assert_not_dispatched::<EmailVerified<User>>();
    Ok(())
}

#[laravel::test]
async fn a_reset_that_cannot_revoke_the_tokens_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(ApiToken::factory() { user_id: user.id }).await?;
    let token = token_for(&app, &user).await;
    db::query!(
        "CREATE FUNCTION refuse() RETURNS trigger AS $$ BEGIN RAISE EXCEPTION 'refused'; END $$ LANGUAGE plpgsql"
    )
    .statement()
    .await?;
    db::query!("CREATE TRIGGER refuse BEFORE DELETE ON api_tokens FOR EACH ROW EXECUTE FUNCTION refuse()")
        .statement()
        .await?;

    reset(&app, &user, &token).await.assert_status(500);

    assert!(
        has_password(&user, "password").await?,
        "the user is told it failed, and it did"
    );
    Ok(())
}

/// The link may be in a mailbox someone else reads, which is why the owner changed the password.
#[laravel::test]
async fn changing_the_password_ends_an_unused_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&app, &user).await;
    app.put("/settings/password")
        .from("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "the-owners-choice"),
            ("password_confirmation", "the-owners-choice"),
        ])
        .await
        .assert_redirect_to("/settings/password");

    reset(&app, &user, &token).await;

    assert!(has_password(&user, "the-owners-choice").await?);
    Ok(())
}

/// The email about a security change links here, and its reader is often signed in.
#[laravel::test]
async fn a_signed_in_user_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&app, &user).await;

    app.get(FORGOT).acting_as(&user).await.assert_ok();
    app.get(format!("/reset-password/{token}"))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post("/reset-password")
        .acting_as(&user)
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-secret"),
            ("password_confirmation", "brand-new-secret"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    assert!(has_password(&user, "brand-new-secret").await?);
    Ok(())
}
