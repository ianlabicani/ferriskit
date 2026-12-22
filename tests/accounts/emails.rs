//! The account emails are the app's own, in HTML and in plain text.

use app::models::User;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail::{self, Email};
use laravel::testing::prelude::*;

fn assert_says(email: &Email, heading: &str, link: &str) {
    let html = email.html().unwrap().replace("&amp;", "&").replace("&#x2f;", "/");
    let text = email.text().unwrap();
    assert!(html.contains(heading) && html.contains(link), "{html}");
    assert!(
        text.contains(heading) && text.contains(link) && !text.contains("<h1>"),
        "{text}"
    );
}

#[laravel::test]
async fn each_account_email_is_the_apps_own_with_its_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let verification = mail.queued::<VerificationEmail>()[0].mailable().clone();
    let link = verification.url.clone();
    assert_says(&mail::render(verification)?, "Confirm your email address", &link);
    let reset = mail.queued::<ResetPasswordEmail>()[0].mailable().clone();
    let link = reset.url.clone();
    assert_says(&mail::render(reset)?, "Choose a new password", &link);
    Ok(())
}
