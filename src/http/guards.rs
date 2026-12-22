use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::features::accounts::{ApiTokenByBearerQuery, RecordApiTokenUseAction};
use crate::models::User;

/// Signs an API request in by its `Authorization: Bearer` token. See `.ai/rules/api.md`.
#[singleton]
pub struct ApiTokenGuard;

impl RequestGuard for ApiTokenGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(bearer) = request.bearer_token() else {
            return Ok(None);
        };
        // A guest, not an error: a client whose token expired must still be able to log in.
        let Some((mut token, owner)) = ApiTokenByBearerQuery.handle(bearer).await? else {
            return Ok(None);
        };
        RecordApiTokenUseAction.handle(&mut token).await?;
        laravel::context::add("api_token", token.id);
        // For `logout`, which revokes the token the request came with.
        request.extensions_mut().insert(token);
        Ok(Some(owner))
    }
}
