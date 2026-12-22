//! Signing in and out of the API: a login issues a token for one device, and logging out revokes the
//! token the request came with.

use laravel::axum::Extension;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::features::access_control::Actor;
use crate::features::accounts::{ApiToken, LoginApiUserAction, RevokeApiTokenAction, UserPolicy};
use crate::http::login_limit::LoginLimit;
use crate::http::resources::IssuedTokenResource;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[validate(required, max_length(255))]
    device_name: String,
}

pub async fn store(login: ValidRequest<Login>) -> laravel::Result<Created<IssuedTokenResource>> {
    let limit = LoginLimit::check(&login.email, login.request()).await?;
    let token = LoginApiUserAction
        .handle(&login.email, &login.password, &login.device_name)
        .await?;
    let Some(token) = token else {
        limit.hit().await?;
        invalid!(email => "These credentials do not match our records.");
    };
    limit.clear().await?;

    Ok(Created(IssuedTokenResource::new(&token)?))
}

pub async fn destroy(actor: Actor, Extension(token): Extension<ApiToken>) -> laravel::Result<NoContent> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    RevokeApiTokenAction.handle(&actor, token.id).await?;

    Ok(NoContent)
}
