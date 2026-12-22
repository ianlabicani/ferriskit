use app::features::accounts::ApiToken;
use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PAGE: &str = "/settings/api-tokens";

async fn confirmed(app: &Application, user: &User) -> TestResponse {
    app.post("/confirm-password")
        .acting_as(user)
        .form([("password", "password")])
        .await
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get(PAGE).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_page_lists_the_users_own_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(ApiToken::factory() { user_id: user.id, name: "Phone" }).await?;
    ApiToken::factory().create().await?;

    let session = confirmed(&app, &user).await;
    let page = app
        .get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia();

    page.component("Settings/ApiTokens/Index");
    insta::assert_json_snapshot!(page.page().props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".auth.user.email" => "[email]",
        ".flags" => "[flags]",
        ".tokens[].id" => "[id]",
        ".tokens[].createdAt" => "[time]",
        ".tokens[].expiresAt" => "[time]",
        ".pagination.pages[].url" => "[url]",
    });
    Ok(())
}

#[laravel::test]
async fn a_name_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let session = confirmed(&app, &user).await;
    app.post(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);
    Ok(())
}

#[laravel::test]
async fn a_new_token_works_for_its_lifetime(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let session = confirmed(&app, &user).await;
    app.post(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .from(PAGE)
        .form([("name", "Deploy script")])
        .await
        .assert_redirect_to(PAGE);

    let token = ApiToken::query().first_or_fail().await?;
    assert_eq!((token.user_id, token.name.as_str()), (user.id, "Deploy script"));
    app.get("/api/v1/user").token(token.plain_text()?).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_user_revokes_their_own_token_and_no_one_elses(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mine = create!(ApiToken::factory() { user_id: user.id }).await?;
    let theirs = ApiToken::factory().create().await?;

    app.delete(format!("{PAGE}/{}", mine.id))
        .acting_as(&user)
        .from(PAGE)
        .await
        .assert_redirect_to(PAGE);
    app.delete(format!("{PAGE}/{}", theirs.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(ApiToken::query().count().await?, 1);
    Ok(())
}

/// Otherwise a browser left open is enough to take away lasting access.
#[laravel::test]
async fn a_token_needs_the_password_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");
    app.post(PAGE)
        .acting_as(&user)
        .form([("name", "Deploy script")])
        .await
        .assert_redirect_to("/confirm-password");
    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}
