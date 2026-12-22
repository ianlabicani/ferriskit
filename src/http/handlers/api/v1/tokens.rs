use laravel::http::Created;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::{ApiTokenListQuery, CreateApiTokenAction, RevokeApiTokenAction, UserPolicy};
use crate::http::props::PaginationProps;
use crate::http::resources::{ApiTokenResource, IssuedTokenResource, PageResource};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreToken {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(actor: Actor) -> laravel::Result<Json<PageResource<ApiTokenResource>>> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let tokens = ApiTokenListQuery.handle(&actor).await?;

    Ok(Json(PageResource {
        data: tokens.items().iter().map(ApiTokenResource::from).collect(),
        pagination: PaginationProps::from(&tokens),
    }))
}

pub async fn store(actor: Actor, Valid(input): Valid<StoreToken>) -> laravel::Result<Created<IssuedTokenResource>> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let token = CreateApiTokenAction.handle(actor.user(), &input.name).await?;

    Ok(Created(IssuedTokenResource::new(&token)?))
}

pub async fn destroy(actor: Actor, Params(token): Params<Uuid>) -> laravel::Result<NoContent> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    RevokeApiTokenAction.handle(&actor, token).await?;

    Ok(NoContent)
}
