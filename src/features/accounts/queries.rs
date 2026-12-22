use laravel::pagination::Paginator;

use super::models::ApiToken;
use crate::features::access_control::Actor;
use crate::models::User;

const PER_PAGE: u64 = 25;

/// The actor's API tokens that still work, newest first, 25 a page.
pub struct ApiTokenListQuery;

impl ApiTokenListQuery {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Paginator<ApiToken>> {
        Ok(ApiToken::query()
            .filter(ApiToken::user_id.eq(actor.user().id))
            .filter(ApiToken::expires_at.gt(laravel::now()))
            .latest(ApiToken::created_at)
            .order_by(ApiToken::id.desc())
            .paginate(PER_PAGE)
            .await?
            .with_query_string())
    }
}

/// The working token a request's bearer token stands for, with its owner; `None` for one that is
/// made up, expired, or revoked.
pub struct ApiTokenByBearerQuery;

impl ApiTokenByBearerQuery {
    pub async fn handle(&self, bearer: &str) -> laravel::Result<Option<(ApiToken, User)>> {
        let Some(id) = ApiToken::id_in(bearer) else {
            return Ok(None);
        };
        let token = ApiToken::query()
            .filter(ApiToken::id.eq(id))
            .filter(ApiToken::expires_at.gt(laravel::now()))
            .first()
            .await?;
        let Some(token) = token else { return Ok(None) };
        let owner = User::find_or_fail(token.user_id).await?;
        Ok(Some((token, owner)))
    }
}
