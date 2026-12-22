use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use super::PaginationProps;
use crate::features::mailbox::MailboxMessage;

#[derive(Serialize, TS)]
pub struct MailboxIndexProps {
    pub messages: Vec<MailboxMessageRow>,
    pub pagination: PaginationProps,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailboxMessageRow {
    pub id: Uuid,
    pub to: String,
    pub subject: String,
    pub sent_at: String,
}

impl From<&MailboxMessage> for MailboxMessageRow {
    fn from(message: &MailboxMessage) -> Self {
        Self {
            id: message.id,
            to: message.recipients.clone(),
            subject: message.subject.clone(),
            sent_at: message.created_at.to_string(),
        }
    }
}

#[derive(Serialize, TS)]
pub struct MailboxShowProps {
    pub message: MailboxMessageDetail,
}

/// The email's bodies as it would have been sent, links included: the page exists only locally.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailboxMessageDetail {
    pub id: Uuid,
    pub to: String,
    pub subject: String,
    pub sent_at: String,
    pub text: Option<String>,
    pub html: Option<String>,
}

impl From<&MailboxMessage> for MailboxMessageDetail {
    fn from(message: &MailboxMessage) -> Self {
        Self {
            id: message.id,
            to: message.recipients.clone(),
            subject: message.subject.clone(),
            sent_at: message.created_at.to_string(),
            text: message.text.clone(),
            html: message.html.clone(),
        }
    }
}
