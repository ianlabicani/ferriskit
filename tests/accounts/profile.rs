use app::features::access_control::{Actor, BootstrapAccessControlAction, Role, SUPER_ADMIN};
use app::features::accounts::{UpdateProfileAction, UserPolicy};
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const PROFILE: &str = "/settings/profile";

async fn root() -> laravel::Result<User> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await
}

/// Signs in through `/login`, so the session holds the user and a test can check it survives.
/// `acting_as` sets the request's user without a session.
async fn signed_in(app: &Application, user: &User) -> TestResponse {
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get(PROFILE).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_profile_page_shows_the_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(PROFILE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Settings/Profile")
        .equals("auth.user.name", user.name.as_str())
        .equals("auth.user.email", user.email.as_str())
        .equals("auth.user.emailVerified", true)
        .equals("can", json!({ "delete": true }));
    Ok(())
}

#[laravel::test]
async fn an_unverified_user_can_still_fix_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get(PROFILE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.emailVerified", false);
    app.patch(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([
            ("name", user.name.as_str()),
            ("email", "fixed@example.com"),
            ("password", "password"),
        ])
        .await
        .assert_redirect_back_without_errors();
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("fixed@example.com"));
    Ok(())
}

#[laravel::test]
async fn renaming_keeps_the_email_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([("name", "Grace Hopper"), ("email", user.email.to_uppercase().as_str())])
        .await
        .assert_redirect_back_without_errors();

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Grace Hopper");
    assert!(user.email_verified_at.is_some());
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_new_email_must_be_verified_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([
            ("name", user.name.as_str()),
            ("email", "New@Example.com"),
            ("password", "password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.email, "new@example.com");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("new@example.com"));
    Ok(())
}

#[laravel::test]
async fn a_new_email_needs_the_current_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    for password in ["", "wrong-password"] {
        app.patch(PROFILE)
            .from(PROFILE)
            .acting_as(&user)
            .form([
                ("name", "Grace Hopper"),
                ("email", "new@example.com"),
                ("password", password),
            ])
            .await
            .assert_redirect_back_with_errors(&["password"]);
    }

    let kept = User::find_or_fail(user.id).await?;
    assert_eq!((kept.name, kept.email), (user.name, user.email));
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn another_accounts_email_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([
            ("name", user.name.as_str()),
            ("email", other.email.as_str()),
            ("password", "password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    Ok(())
}

#[laravel::test]
async fn deleting_the_account_needs_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = signed_in(&app, &user).await;

    app.delete(PROFILE)
        .from(PROFILE)
        .with_cookies_from(&session)
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_authenticated_as(&user);
    assert!(User::find(user.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn deleting_the_account_signs_out_and_removes_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();
    assert!(User::find(user.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_protected_account_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let root = root().await?;

    app.get(PROFILE)
        .acting_as(&root)
        .await
        .assert_inertia()
        .equals("can", json!({ "delete": false }));
    app.delete(PROFILE)
        .acting_as(&root)
        .form([("password", "password")])
        .await
        .assert_forbidden();
    assert!(User::find(root.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_stays_and_sees_why(app: Application) -> laravel::Result<()> {
    let root = root().await?;
    let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let admin = User::factory().create().await?;
    admin.roles().attach([&super_admin]).await?;
    root.roles().detach([&super_admin]).await?;
    let session = signed_in(&app, &admin).await;

    app.delete(PROFILE)
        .from(PROFILE)
        .with_cookies_from(&session)
        .form([("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["roles"])
        .assert_authenticated_as(&admin);
    assert!(User::find(admin.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn an_account_is_managed_only_by_its_owner(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let root = root().await?;

    assert!(owner.can(UserPolicy::update, &owner).await?);
    assert!(owner.can(UserPolicy::delete, &owner).await?);
    assert!(!other.can(UserPolicy::update, &owner).await?);
    assert!(!other.can(UserPolicy::delete, &owner).await?);
    assert!(root.can(UserPolicy::update, &root).await?);
    assert!(
        !root.can(UserPolicy::delete, &root).await?,
        "a protected account cannot be deleted"
    );
    Ok(())
}

#[laravel::test]
async fn the_profile_page_props(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada Lovelace", email: "ada@example.com" }).await?;

    let page = app.get(PROFILE).acting_as(&user).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".auth.user.id" => "[id]",
    });
    Ok(())
}

#[laravel::test]
async fn an_unverified_user_can_close_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.delete(PROFILE)
        .from(PROFILE)
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/");
    assert!(User::find(user.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn the_profile_page_keeps_the_shared_app_name(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let dashboard = app.get("/dashboard").acting_as(&user).await.assert_inertia();
    let app_name = dashboard.page().props["name"].clone();

    app.get(PROFILE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("name", app_name);
    Ok(())
}

#[laravel::test]
async fn guessing_the_password_through_account_deletion_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guess = || {
        app.delete(PROFILE)
            .acting_as(&user)
            .form([("password", "wrong-password")])
    };
    for _ in 0..6 {
        guess().await;
    }

    guess().await.assert_status(429);
    Ok(())
}

#[laravel::test]
async fn guessing_the_password_through_a_new_email_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guess = || {
        app.patch(PROFILE).acting_as(&user).form([
            ("name", user.name.as_str()),
            ("email", "new@example.com"),
            ("password", "wrong-password"),
        ])
    };
    for _ in 0..6 {
        guess().await;
    }

    guess().await.assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_new_email_is_unverified_even_if_the_old_one_was_verified_meanwhile(
    _app: Application,
) -> laravel::Result<()> {
    let made = User::factory().unverified().create().await?;
    let loaded = User::find_or_fail(made.id).await?;
    let mut user = loaded.clone();
    update!(user {
        email_verified_at: laravel::now()
    })
    .await?;

    UpdateProfileAction
        .handle(&Actor::trusted(loaded), "Ada", Some("someone-else@example.com"))
        .await?;

    let user = User::find_or_fail(made.id).await?;
    assert_eq!(user.email, "someone-else@example.com");
    assert!(user.email_verified_at.is_none());
    Ok(())
}

/// The email a rename was sent with may be older than one the owner has set since.
#[laravel::test]
async fn a_rename_never_brings_an_old_email_back(app: Application) -> laravel::Result<()> {
    let loaded = User::factory().create().await?;
    let mut user = loaded.clone();
    laravel::model::update!(user {
        email: "new@example.com"
    })
    .await?;

    app.patch("/settings/profile")
        .from("/settings/profile")
        .acting_as(&loaded)
        .form([("name", "Renamed"), ("email", loaded.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(
        (user.name.as_str(), user.email.as_str()),
        ("Renamed", "new@example.com")
    );
    Ok(())
}

/// An intruder's request must not outrun the owner's reset, or the reset link would then go to them.
#[laravel::test]
async fn a_profile_or_account_is_left_alone_when_the_password_was_reset_meanwhile(
    app: Application,
) -> laravel::Result<()> {
    let checked = User::factory().create().await?;
    let mut user = checked.clone();
    laravel::model::update!(user {
        password: laravel::hash::make("the-owners-choice").await?
    })
    .await?;

    app.patch("/settings/profile")
        .from("/settings/profile")
        .acting_as(&checked)
        .form([
            ("name", "Ada"),
            ("email", "intruder@example.com"),
            ("password", "password"),
        ])
        .await
        .assert_unauthorized();
    app.delete("/settings/profile")
        .from("/settings/profile")
        .acting_as(&checked)
        .form([("password", "password")])
        .await
        .assert_unauthorized();

    assert_eq!(User::find_or_fail(user.id).await?.email, checked.email);
    Ok(())
}
