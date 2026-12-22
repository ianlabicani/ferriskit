//! The signed-in user's tokens. A token cannot make another, or a stolen one would never run out: a
//! client gets its own by logging in, and a script's is made on the site.

use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::{ApiTokenListQuery, RevokeApiTokenAction, UserPolicy};
use crate::http::props::PaginationProps;
use crate::http::resources::{ApiTokenResource, PageResource};

pub async fn index(actor: Actor) -> laravel::Result<Json<PageResource<ApiTokenResource>>> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let tokens = ApiTokenListQuery.handle(&actor).await?;

    Ok(Json(PageResource {
        data: tokens.items().iter().map(ApiTokenResource::from).collect(),
        pagination: PaginationProps::from(&tokens),
    }))
}

pub async fn destroy(actor: Actor, Params(token): Params<Uuid>) -> laravel::Result<NoContent> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    RevokeApiTokenAction.handle(&actor, token).await?;

    Ok(NoContent)
}
