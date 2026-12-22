use super::models::Authenticator;
use crate::models::User;

/// The user's authenticator, on or waiting to be confirmed.
pub struct AuthenticatorQuery;

impl AuthenticatorQuery {
    pub async fn handle(&self, user: &User) -> laravel::Result<Option<Authenticator>> {
        Authenticator::query()
            .filter(Authenticator::user_id.eq(user.id))
            .first()
            .await
    }
}
