use laravel::auth::{Access, policy};

use super::is_enabled;
use crate::models::User;

/// Anyone may read the mailbox when it is enabled, guests too, since a reset link is read signed
/// out. Otherwise it does not exist: a 404, never a 403.
pub struct MailboxPolicy;

#[policy]
impl MailboxPolicy {
    pub fn view_any(_user: Option<&User>) -> Access {
        if is_enabled(&laravel::config()) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
