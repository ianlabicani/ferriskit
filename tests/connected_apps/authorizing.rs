//! The page where a user approves or denies an app.

use app::features::access_control::Actor;
use app::features::connected_apps::{AppClient, AppGrant, ApproveAppAction};
use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::{CALLBACK, CHALLENGE, answer, asking, confirmed};

#[laravel::test]
async fn a_guest_signs_in_first_and_comes_back(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;

    let sent_to_login = app.get(asking(&client, &[])).await;
    sent_to_login.assert_redirect_to("/login");
    let back = app
        .post("/login")
        .with_cookies_from(&sent_to_login)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    assert!(back.header("location").unwrap().contains("/oauth/authorize?"));
    Ok(())
}

#[laravel::test]
async fn the_page_names_the_app_and_where_the_user_goes_next(app: Application) -> laravel::Result<()> {
    let client = create!(AppClient::factory() { name: "Claude" }).await?;
    let user = User::factory().create().await?;

    let session = confirmed(&app, &user).await;
    let page = app
        .get(asking(&client, &[]))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia();

    page.component("OAuth/Authorize");
    insta::assert_json_snapshot!(page.page().props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".auth.user.email" => "[email]",
        ".flags" => "[flags]",
        ".request.client_id" => "[id]",
    });
    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_unverified_user_cannot_connect_an_app(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().unverified().create().await?;

    app.post("/oauth/authorize")
        .acting_as(&user)
        .form(answer(&client))
        .await
        .assert_redirect_to("/verify-email");
    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

/// One that registered before its site was taken off the list, or before there was one.
#[laravel::test]
async fn a_registered_app_whose_site_is_not_trusted_cannot_be_approved(app: Application) -> laravel::Result<()> {
    let evil = "https://evil.test/callback";
    let client = create!(AppClient::factory() { redirect_uris: vec![evil.to_string()] }).await?;
    let user = User::factory().create().await?;
    let session = confirmed(&app, &user).await;

    app.get(asking(&client, &[("redirect_uri", evil)]))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_bad_request();
    let mut approval = answer(&client);
    approval[1].1 = evil.to_string();
    app.post("/oauth/authorize")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form(approval)
        .await
        .assert_bad_request();

    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

/// Never sent on to the address it named: anyone can register an app.
#[laravel::test]
async fn a_request_that_cannot_be_trusted_stops_here(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;

    let session = confirmed(&app, &user).await;
    for change in [
        ("client_id", "019b0000-0000-7000-8000-000000000000"),
        ("client_id", "nobody"),
        ("redirect_uri", "https://evil.test/callback"),
        ("redirect_uri", "https://claude.ai/callback/more"),
        ("response_type", "token"),
        ("code_challenge", "short"),
        ("code_challenge_method", "plain"),
        ("resource", "https://other.test/mcp"),
    ] {
        let response = app
            .get(asking(&client, &[change]))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        response.assert_bad_request().assert_header_missing("location");
    }
    for resource in ["http://localhost:8000/mcp", "http://localhost:8000/mcp/"] {
        app.get(asking(&client, &[("resource", resource)]))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn an_answer_cannot_name_another_address(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;
    let mut forged = answer(&client);
    forged[1].1 = "https://evil.test/callback".to_string();

    let session = confirmed(&app, &user).await;
    for method in ["post", "delete"] {
        let request = match method {
            "post" => app.post("/oauth/authorize"),
            _ => app.delete("/oauth/authorize"),
        };
        let response = request
            .acting_as(&user)
            .with_cookies_from(&session)
            .form(forged.clone())
            .await;
        response.assert_bad_request().assert_header_missing("location");
    }
    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn denying_tells_the_app_and_gives_it_nothing(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;

    let response = app
        .delete("/oauth/authorize")
        .acting_as(&user)
        .form(answer(&client))
        .await;

    assert_eq!(
        response.header("location"),
        Some("https://claude.ai/callback?error=access_denied&state=a%20b%26c&iss=http%3A%2F%2Flocalhost%3A8000")
    );
    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

/// Inertia cannot follow a redirect to another site, so it is told to load the address.
#[laravel::test]
async fn approving_from_the_page_leaves_it(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;

    let session = confirmed(&app, &user).await;
    app.post("/oauth/authorize")
        .acting_as(&user)
        .with_cookies_from(&session)
        .header("X-Inertia", "true")
        .form(answer(&client))
        .await
        .assert_status(409)
        .assert_header_contains("X-Inertia-Location", "https://claude.ai/callback?code=");
    Ok(())
}

/// Otherwise a browser left open is enough to connect an app that keeps access.
#[laravel::test]
async fn an_approval_needs_the_password_and_comes_back_to_the_request(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;

    app.post("/oauth/authorize")
        .acting_as(&user)
        .form(answer(&client))
        .await
        .assert_redirect_to("/confirm-password");
    assert_eq!(AppGrant::query().count().await?, 0);

    let asked = app.get(asking(&client, &[])).acting_as(&user).await;
    asked.assert_redirect_to("/confirm-password");
    let back = app
        .post("/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&asked)
        .form([("password", "password")])
        .await;
    assert!(back.header("location").unwrap().contains("/oauth/authorize?"));
    Ok(())
}

#[laravel::test]
async fn an_approval_whose_password_changed_meanwhile_is_refused(_app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let checked = User::factory().create().await?;
    let mut user = checked.clone();
    update!(user {
        password: laravel::hash::make("brand-new-secret").await?
    })
    .await?;

    let refused = ApproveAppAction
        .handle(&Actor::trusted(checked), client.id, CALLBACK, CHALLENGE)
        .await;

    assert!(refused.is_err());
    assert_eq!(AppGrant::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_new_approval_beyond_fifty_replaces_the_oldest(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let user = User::factory().create().await?;
    let oldest = create!(AppGrant::factory() { user_id: user.id }).await?;
    app.travel(1.minutes());
    for _ in 0..49 {
        create!(AppGrant::factory() { user_id: user.id }).await?;
    }

    ApproveAppAction
        .handle(&Actor::trusted(user), client.id, CALLBACK, CHALLENGE)
        .await?;

    assert_eq!(AppGrant::query().count().await?, 50);
    assert!(AppGrant::find(oldest.id).await?.is_none());
    Ok(())
}
