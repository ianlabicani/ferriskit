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
