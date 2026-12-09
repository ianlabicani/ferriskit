use laravel::mail::{Email, SentMessage, Transport};

use super::actions::StoreMailboxMessageAction;

/// The `mailbox` mailer: stores each email instead of sending it. `src/app.rs` registers the
/// mailer only when [`super::is_enabled`], so selecting it in staging or production fails to send.
pub struct MailboxTransport;

impl Transport for MailboxTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let recipients = email
            .to()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let message = StoreMailboxMessageAction
            .handle(&recipients, email.subject(), email.text(), email.html())
            .await?;

        Ok(SentMessage::new(message.id.to_string()))
    }
}
