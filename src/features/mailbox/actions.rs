use laravel::model::create;

use super::models::MailboxMessage;

/// Keeps an email the `mailbox` mailer would have sent.
pub struct StoreMailboxMessageAction;

impl StoreMailboxMessageAction {
    pub async fn handle(
        &self,
        recipients: &str,
        subject: &str,
        text: Option<&str>,
        html: Option<&str>,
    ) -> laravel::Result<MailboxMessage> {
        create!(MailboxMessage {
            recipients,
            subject,
            text,
            html
        })
        .await
    }
}
