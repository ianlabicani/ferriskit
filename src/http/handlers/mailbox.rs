//! The local dev mailbox at `/dev/mailbox`. Guests may read it, since reset links are read signed
//! out; unless `mailbox::is_enabled`, every request is a 404 (`MailboxPolicy`).

use laravel::auth::Auth;
use laravel::inertia::{self, Page};

use crate::features::mailbox::{MailboxMessage, MailboxMessageListQuery, MailboxPolicy};
use crate::http::props::{
    MailboxIndexProps, MailboxMessageDetail, MailboxMessageRow, MailboxShowProps, PaginationProps,
};
use crate::models::User;

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    auth.authorize(MailboxPolicy::view_any, ()).await?;

    let messages = MailboxMessageListQuery.handle().await?;

    Ok(inertia::render(
        "Dev/Mailbox/Index",
        MailboxIndexProps {
            messages: messages.items().iter().map(MailboxMessageRow::from).collect(),
            pagination: PaginationProps::from(&messages),
        },
    ))
}

pub async fn show(auth: Auth<User>, message: MailboxMessage) -> laravel::Result<Page> {
    auth.authorize(MailboxPolicy::view_any, ()).await?;

    Ok(inertia::render(
        "Dev/Mailbox/Show",
        MailboxShowProps {
            message: MailboxMessageDetail::from(&message),
        },
    ))
}
