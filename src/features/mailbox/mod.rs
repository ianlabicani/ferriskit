//! The local dev mailbox: the `mailbox` mailer stores each email so `/dev/mailbox` can show it.
//! Only when [`is_enabled`]. See `.ai/rules/features/mailbox.md`.

mod actions;
mod models;
mod policies;
mod queries;
mod transport;

pub use actions::StoreMailboxMessageAction;
pub use models::{MailboxMessage, MailboxMessageFactory};
pub use policies::MailboxPolicy;
pub use queries::MailboxMessageListQuery;
pub use transport::MailboxTransport;

use laravel::config::Config;
use laravel::config::app::Environment;

/// The mailbox is on only when `MAIL_MAILER=mailbox` on a developer's machine or in the test suite.
/// Staging and production never qualify: the page shows every reset link to anyone.
pub fn is_enabled(config: &Config) -> bool {
    matches!(config.app.env, Environment::Local | Environment::Testing) && config.mail.default == "mailbox"
}
