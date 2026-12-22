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

/// A session briefly holds a new API token and new recovery codes, for the next page to show.
#[laravel::test]
async fn stored_sessions_are_encrypted(_app: Application) {
    assert!(laravel::config().session.encrypt);
}

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_envs([("TRUSTED_PROXIES", "127.0.0.1, 10.0.0.0/8")])
        .create()
}

async fn sixth_login_from_another_visitor(app: &Application) -> laravel::testing::TestResponse {
    let log_in = async |visitor: &str| {
        app.post("/login")
            .from("/login")
            .header("X-Forwarded-For", visitor)
            .form([("email", "ada@example.com"), ("password", "wrong")])
            .await
    };
    for _ in 0..5 {
        log_in("203.0.113.1").await;
    }
    log_in("203.0.113.2").await
}

#[laravel::test(app = behind_a_proxy)]
async fn visitors_behind_a_trusted_proxy_are_limited_apart(app: Application) {
    sixth_login_from_another_visitor(&app)
        .await
        .assert_redirect_back_with_errors(&["email"]);
}

/// Otherwise a guesser would name a new address for every try.
#[laravel::test]
async fn a_visitor_cannot_name_their_own_address(app: Application) {
    sixth_login_from_another_visitor(&app).await.assert_status(429);
}

/// Trusting everyone would let a visitor name a new address for every guess.
#[test]
fn trusting_every_address_stops_the_app_from_starting() {
    for everyone in ["*", "0.0.0.0/0", "10.0.0.1, ::/0"] {
        let started = std::panic::catch_unwind(|| {
            app::testing::configure()
                .with_envs([("TRUSTED_PROXIES", everyone)])
                .create()
        });
        assert!(started.is_err(), "{everyone}");
    }
}

/// Otherwise a guesser with many addresses gets five tries a minute from each of them.
#[laravel::test(app = behind_a_proxy)]
async fn an_account_limits_the_tries_from_all_addresses_together(app: Application) {
    let try_from = async |visitor: usize, email: &str| {
        app.post("/login")
            .from("/login")
            .header("X-Forwarded-For", format!("203.0.113.{visitor}"))
            .form([("email", email), ("password", "wrong")])
            .await
    };
    for number in 0..100 {
        try_from(number / 5, "ada@example.com").await.assert_redirect();
    }

    try_from(200, "ada@example.com").await.assert_status(429);
    try_from(200, "grace@example.com").await.assert_redirect();
}
