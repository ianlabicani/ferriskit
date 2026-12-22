//! The local dev mailbox: the `mailbox` mailer stores each email, and `/dev/mailbox` shows them.

use app::features::mailbox::MailboxMessage;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const MAILBOX: &str = "/dev/mailbox";

/// The test suite's environment with the mailbox selected, as `.env.example` selects it locally.
/// (`refresh_database` refuses `APP_ENV=local`.)
fn mailbox_app() -> Application {
    app::testing::configure().with_env("MAIL_MAILER", "mailbox").create()
}

#[laravel::test(app = mailbox_app)]
async fn the_mailbox_mailer_stores_each_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let stored = MailboxMessage::query().get().await?;
    assert_eq!(stored.len(), 1);
    assert!(stored[0].recipients.contains(&user.email));
    assert_eq!(stored[0].subject, "Reset your password");
    assert!(
        stored[0]
            .text
            .as_deref()
            .is_some_and(|text| text.contains("/reset-password/"))
    );
    Ok(())
}

#[laravel::test(app = mailbox_app)]
async fn the_mailbox_lists_the_newest_email_first(app: Application) -> laravel::Result<()> {
    create!(MailboxMessage::factory() { subject: "Older" }).await?;
    create!(MailboxMessage::factory() { subject: "Newer" }).await?;

    app.get(MAILBOX)
        .await
        .assert_inertia()
        .component("Dev/Mailbox/Index")
        .equals("messages.0.subject", "Newer")
        .equals("messages.1.subject", "Older")
        .equals("pagination.total", 2);
    Ok(())
}

#[laravel::test(app = mailbox_app)]
async fn a_guest_reads_one_email(app: Application) -> laravel::Result<()> {
    let message = create!(MailboxMessage::factory() {
        recipients: "ada@example.com",
        subject: "Verify your email",
        text: "Open http://localhost:8000/verify-email/1/abc",
    })
    .await?;

    app.get(format!("{MAILBOX}/{}", message.id))
        .await
        .assert_inertia()
        .component("Dev/Mailbox/Show")
        .equals("message.to", "ada@example.com")
        .equals("message.subject", "Verify your email")
        .equals("message.text", "Open http://localhost:8000/verify-email/1/abc");
    Ok(())
}

#[laravel::test]
async fn the_mailbox_is_not_found_unless_selected(app: Application) -> laravel::Result<()> {
    let message = MailboxMessage::factory().create().await?;
    let admin = User::factory().create().await?;

    app.get(MAILBOX).await.assert_not_found();
    app.get(MAILBOX).acting_as(&admin).await.assert_not_found();
    app.get(format!("{MAILBOX}/{}", message.id)).await.assert_not_found();
    Ok(())
}

#[laravel::test(app = mailbox_app)]
async fn the_mailbox_page_props(app: Application) -> laravel::Result<()> {
    create!(MailboxMessage::factory() { recipients: "Ada <ada@example.com>", subject: "Verify your email" }).await?;

    let page = app.get(MAILBOX).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".messages[].id" => "[id]",
        ".messages[].sentAt" => "[time]",
    });
    Ok(())
}

#[laravel::test(app = mailbox_app)]
async fn the_mailbox_message_props(app: Application) -> laravel::Result<()> {
    let message = create!(MailboxMessage::factory() {
        recipients: "Ada <ada@example.com>",
        subject: "Verify your email",
        text: "Open http://localhost:8000/verify-email/1/abc",
        html: "<p>Open the link</p>",
    })
    .await?;

    let page = app.get(format!("{MAILBOX}/{}", message.id)).await.assert_inertia();
    insta::assert_json_snapshot!(page.page().props, {
        ".flags" => "[flags]",
        ".message.id" => "[id]",
        ".message.sentAt" => "[time]",
    });
    Ok(())
}
