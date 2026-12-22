//! The signed-in user's API tokens. A new token's secret is flashed once; the page can never ask for
//! it again.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::{ApiTokenListQuery, CreateApiTokenAction, RevokeApiTokenAction, UserPolicy};
use crate::http::props::{ApiTokenIndexProps, ApiTokenRow, NewApiToken, PaginationProps, Toast};
use crate::mail::{SecurityChange, tell};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApiToken {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let tokens = ApiTokenListQuery.handle(&actor).await?;

    Ok(inertia::render(
        "Settings/ApiTokens/Index",
        ApiTokenIndexProps {
            tokens: tokens.items().iter().map(ApiTokenRow::from).collect(),
            pagination: PaginationProps::from(&tokens),
        },
    ))
}

pub async fn store(actor: Actor, Valid(input): Valid<StoreApiToken>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let token = CreateApiTokenAction.handle(actor.user(), &input.name).await?;
    // A login over the API makes one too, but an email for each would soon go unread.
    let name = token.name.clone();
    tell(actor.user(), SecurityChange::ApiTokenCreated { name }).await?;

    inertia::flash(
        "newApiToken",
        NewApiToken {
            id: token.id,
            name: token.name.clone(),
            secret: token.plain_text()?,
        },
    )?;
    Ok(Redirect::back())
}

pub async fn destroy(actor: Actor, Params(token): Params<Uuid>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    RevokeApiTokenAction.handle(&actor, token).await?;

    inertia::flash("toast", Toast::success("Token revoked."))?;
    Ok(Redirect::back())
}
