use app::features::passkeys::Passkey;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::confirmed;

const PAGE: &str = "/settings/passkeys";

#[laravel::test]
async fn guests_log_in_first(app: Application) {
    app.get(PAGE).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_user_sees_only_their_own_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Passkey::factory() { user_id: user.id, name: "My phone" }).await?;
    Passkey::factory().create().await?;
    let session = confirmed(&app, &user).await;

    let response = app.get(PAGE).acting_as(&user).with_cookies_from(&session).await;
    let page = response.assert_inertia();
    page.component("Settings/Passkeys");

    insta::assert_json_snapshot!(page.page().props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".auth.user.email" => "[email]",
        ".passkeys[].id" => "[id]",
        ".passkeys[].createdAt" => "[time]",
    });
    Ok(())
}

#[laravel::test]
async fn a_user_removes_a_passkey(app: Application) -> laravel::Result<()> {
    let passkey = Passkey::factory().create().await?;
    let user = User::find_or_fail(passkey.user_id).await?;
    let session = confirmed(&app, &user).await;

    app.delete(format!("{PAGE}/{}", passkey.id))
        .from(PAGE)
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to(PAGE);

    assert_eq!(Passkey::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn another_users_passkey_looks_missing(app: Application) -> laravel::Result<()> {
    let passkey = Passkey::factory().create().await?;
    let user = User::factory().create().await?;
    let session = confirmed(&app, &user).await;

    app.delete(format!("{PAGE}/{}", passkey.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_not_found();

    assert_eq!(Passkey::query().count().await?, 1);
    Ok(())
}
