use laravel::pagination::Paginator;

use super::models::MailboxMessage;

const PER_PAGE: u64 = 25;

/// Kept emails, newest first, 25 a page.
pub struct MailboxMessageListQuery;

impl MailboxMessageListQuery {
    pub async fn handle(&self) -> laravel::Result<Paginator<MailboxMessage>> {
        Ok(MailboxMessage::query()
            .order_by(MailboxMessage::id.desc())
            .paginate(PER_PAGE)
            .await?
            .with_query_string())
    }
}
