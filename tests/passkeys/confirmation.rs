use app::models::User;
use laravel::testing::prelude::*;

use crate::support::{begin_confirmation, begin_sign_in, form, recording, registered};

const PAGE: &str = "/settings/passkeys";
const CONFIRM: &str = "/confirm-password";

#[laravel::test]
async fn a_passkey_confirms_in_place_of_the_password(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    let sent = app.get(PAGE).acting_as(&user).await;
    sent.assert_redirect_to(CONFIRM);
    begin_confirmation("one", &user, &recording().first).await?;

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
    begin_confirmation("one", &other, &recording().first).await?;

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

/// An answer given to sign in, or by someone else to confirm, opens nothing here.
#[laravel::test]
async fn an_answer_to_another_question_confirms_nothing(app: Application) -> laravel::Result<()> {
    let (user, _) = registered(&app).await?;
    let other = User::factory().create().await?;
    begin_sign_in("one", &recording().first).await?;
    begin_confirmation("two", &other, &recording().first).await?;

    for ceremony in ["one", "two"] {
        app.post("/passkeys/confirm")
            .from(CONFIRM)
            .acting_as(&user)
            .form(form(ceremony, &recording().first))
            .await
            .assert_invalid_messages(&[("passkey", "That took too long. Please try again.")]);
    }
    Ok(())
}
