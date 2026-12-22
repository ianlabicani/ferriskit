use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// One email the `mailbox` mailer kept instead of sending.
#[model]
pub struct MailboxMessage {
    pub id: Uuid,
    pub recipients: String,
    pub subject: String,
    pub text: Option<String>,
    pub html: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(MailboxMessage)]
pub struct MailboxMessageFactory;

impl MailboxMessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MailboxMessage> {
        create!(MailboxMessage {
            recipients: fake.email(),
            subject: fake.sentence(),
        })
    }
}
