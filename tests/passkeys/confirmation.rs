use app::models::User;
use laravel::testing::prelude::*;

use crate::support::{begin_sign_in, form, recording, registered};

const PAGE: &str = "/settings/passkeys";
const CONFIRM: &str = "/confirm-password";

#[laravel::test]
async fn a_passkey_confirms_in_place_of_the_password(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    let sent = app.get(PAGE).acting_as(&user).await;
    sent.assert_redirect_to(CONFIRM);
    begin_sign_in("one", &recording().first).await?;

    let confirmed = app
        .post("/passkeys/confirm")
        .acting_as(&user)
        .with_cookies_from(&sent)
        .form(form("one", &recording().first))
        .await;

    confirmed.assert_redirect_to(PAGE);
    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn another_users_passkey_confirms_nothing(app: Application) -> laravel::Result<()> {
    registered(&app).await?;
    let other = User::factory().create().await?;
    begin_sign_in("one", &recording().first).await?;

    let refused = app
        .post("/passkeys/confirm")
        .from(CONFIRM)
        .acting_as(&other)
        .form(form("one", &recording().first))
        .await;

    refused.assert_invalid_messages(&[("passkey", "This passkey belongs to another account.")]);
    app.get(PAGE)
        .acting_as(&other)
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to(CONFIRM);
    Ok(())
}

#[laravel::test]
async fn it_is_offered_only_to_users_who_have_one(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    let other = User::factory().create().await?;

    for (user, has) in [(user, true), (other, false)] {
        let response = app.get(CONFIRM).acting_as(&user).await;
        let page = response.assert_inertia();
        assert_eq!(page.page().props["hasPasskeys"], has);
    }
    Ok(())
}
