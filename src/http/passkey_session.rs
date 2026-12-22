//! A browser a passkey signed in stays signed in only while that passkey exists, so removing a stolen
//! device's passkey signs the device out.

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::passkeys::PasskeyExistsQuery;
use crate::models::User;

const OPENED_BY: &str = "passkey.opened_by";

pub fn remember(session: &Session, passkey: Uuid) {
    session.put(OPENED_BY, passkey);
}

/// Keeps this browser signed in when its own passkey is the one its user removes here.
pub fn outlive(session: &Session, removed: Uuid) {
    if session.get::<Uuid>(OPENED_BY) == Some(removed) {
        keep(session);
    }
}

/// Keeps this browser signed in whatever becomes of its passkey.
pub fn keep(session: &Session) {
    session.forget(OPENED_BY);
}

/// Asks the database only in a browser a passkey signed in.
#[middleware]
pub async fn end_without_passkey(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(passkey) = session.get::<Uuid>(OPENED_BY)
        && !PasskeyExistsQuery.handle(passkey).await?
    {
        auth.logout_current_device().await?;
    }
    Ok(next.run(request).await)
}
