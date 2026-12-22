use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders_for_guests(app: Application) {
    app.get("/login").await.assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn a_user_logs_in_and_lands_where_they_were_going(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;
    app.get("/dashboard").await.assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "secret-password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn wrong_credentials_fail_on_the_email_field(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled_after_five_failures(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;
    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "secret-password")])
        .await
        .assert_status(429)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn attempts_sent_at_once_do_not_slip_past_the_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guess = async || {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .status()
    };

    let answers = tokio::join!(guess(), guess(), guess(), guess(), guess(), guess(), guess(), guess());

    let answers: [_; 8] = answers.into();
    assert_eq!(answers.iter().filter(|status| status.as_u16() == 429).count(), 3);
    Ok(())
}

#[laravel::test]
async fn one_address_cannot_try_a_password_on_many_accounts(app: Application) {
    for account in 0..30 {
        app.post("/login")
            .form([
                ("email", format!("user{account}@example.com")),
                ("password", "guess".into()),
            ])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", "another@example.com"), ("password", "guess")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn a_signed_in_user_is_sent_from_login_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn every_page_shares_the_signed_in_user_and_nothing_more(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .scope("auth.user", |shared| {
            shared
                .equals("id", user.id)
                .equals("name", &user.name)
                .equals("email", &user.email)
                .equals("emailVerified", true)
        });
    Ok(())
}

#[laravel::test]
async fn guests_share_no_user(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("auth.user", serde_json::Value::Null);
}
