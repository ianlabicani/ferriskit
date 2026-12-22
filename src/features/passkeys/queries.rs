use laravel::str::Uuid;

use super::models::Passkey;
use crate::features::access_control::Actor;

/// The actor's passkeys, newest first. Unpaged: each is made by hand on a device.
pub struct PasskeyListQuery;

impl PasskeyListQuery {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Vec<Passkey>> {
        Passkey::query()
            .filter(Passkey::user_id.eq(actor.user().id))
            .latest(Passkey::created_at)
            .order_by(Passkey::id.desc())
            .get()
            .await
    }
}

/// Whether a passkey is still there, for a browser it signed in.
pub struct PasskeyExistsQuery;

impl PasskeyExistsQuery {
    pub async fn handle(&self, id: Uuid) -> laravel::Result<bool> {
        Passkey::query().filter(Passkey::id.eq(id)).exists().await
    }
}
