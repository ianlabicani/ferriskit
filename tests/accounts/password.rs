use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PASSWORD: &str = "/settings/password";

async fn signed_in(app: &Application, user: &User) -> TestResponse {
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
}

fn change(current: &str, new: &str, confirmation: &str) -> [(&'static str, String); 3] {
    [
        ("current_password", current.to_string()),
        ("password", new.to_string()),
        ("password_confirmation", confirmation.to_string()),
    ]
}

async fn has_password(user: &User, password: &str) -> laravel::Result<bool> {
    let user = User::find_or_fail(user.id).await?;
    Ok(laravel::hash::check(password, user.password.as_str()).await)
}

#[laravel::test]
async fn the_password_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(PASSWORD)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Settings/Password");
    Ok(())
}

#[laravel::test]
async fn unverified_users_are_sent_to_verify(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(PASSWORD)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    Ok(())
}

#[laravel::test]
async fn the_current_password_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(PASSWORD)
        .from(PASSWORD)
        .acting_as(&user)
        .form(change("wrong-password", "brand-new-secret", "brand-new-secret"))
        .await
        .assert_redirect_back_with_errors(&["current_password"]);
    assert!(has_password(&user, "password").await?);
    Ok(())
}

#[laravel::test]
async fn the_new_password_must_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(PASSWORD)
        .from(PASSWORD)
        .acting_as(&user)
        .form(change("password", "brand-new-secret", "something-else"))
        .await
        .assert_redirect_back_with_errors(&["password"]);
    Ok(())
}

#[laravel::test]
async fn changing_the_password_keeps_this_device_and_signs_out_the_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let this_device = signed_in(&app, &user).await;
    let other_device = signed_in(&app, &user).await;

    let changed = app
        .put(PASSWORD)
        .from(PASSWORD)
        .with_cookies_from(&this_device)
        .form(change("password", "brand-new-secret", "brand-new-secret"))
        .await;
    changed
        .assert_redirect_back_without_errors()
        .assert_authenticated_as(&user);

    assert!(has_password(&user, "brand-new-secret").await?);
    assert!(!has_password(&user, "password").await?);
    app.get("/dashboard").with_cookies_from(&changed).await.assert_ok();
    app.get("/dashboard")
        .with_cookies_from(&other_device)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn password_changes_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for _ in 0..6 {
        app.put(PASSWORD).from(PASSWORD).acting_as(&user).await;
    }

    app.put(PASSWORD)
        .acting_as(&user)
        .form(change("password", "brand-new-secret", "brand-new-secret"))
        .await
        .assert_status(429);
    Ok(())
}

/// A request that checked the old password just before a reset must not undo it.
#[laravel::test]
async fn a_password_reset_meanwhile_is_not_overwritten(app: Application) -> laravel::Result<()> {
    let checked = User::factory().create().await?;
    let mut user = checked.clone();
    laravel::model::update!(user {
        password: laravel::hash::make("the-owners-choice").await?
    })
    .await?;

    app.put(PASSWORD)
        .from(PASSWORD)
        .acting_as(&checked)
        .form(change("password", "an-intruders-choice", "an-intruders-choice"))
        .await
        .assert_unauthorized();

    assert!(has_password(&user, "the-owners-choice").await?);
    Ok(())
}

/// Each change ends the owner's unused reset link, so an intruder must not make them without end.
#[laravel::test]
async fn the_password_changes_ten_times_an_hour_at_most(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let again = async || {
        app.travel(laravel::time::ToSpan::seconds(11));
        let user = User::find_or_fail(user.id).await?;
        let form = change("password", "password", "password");
        Ok::<_, laravel::Error>(app.put(PASSWORD).from(PASSWORD).acting_as(&user).form(form).await)
    };
    for _ in 0..10 {
        again().await?.assert_redirect_to(PASSWORD);
    }

    again().await?.assert_status(429);
    Ok(())
}
