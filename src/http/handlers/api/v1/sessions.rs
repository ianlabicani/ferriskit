//! Signing in and out of the API: a login issues a token for one device, and logging out revokes the
//! token the request came with.

use laravel::axum::Extension;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::features::access_control::Actor;
use crate::features::accounts::{ApiLogin, ApiToken, LoginApiUserAction, RevokeApiTokenAction, UserPolicy};
use crate::http::login_limit::LoginLimit;
use crate::http::resources::{IssuedTokenResource, LoginChallengeResource};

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

/// Answers 201 with a token, or 202 with a challenge when the account has two-factor on.
pub async fn store(login: ValidRequest<Login>) -> laravel::Result<Response> {
    let limit = LoginLimit::check(&login.email, login.request()).await?;
    let outcome = LoginApiUserAction
        .handle(&login.email, &login.password, &login.device_name)
        .await?;
    let Some(outcome) = outcome else {
        limit.hit().await?;
        invalid!(email => "These credentials do not match our records.");
    };
    limit.clear().await?;

    Ok(match outcome {
        ApiLogin::Issued(token) => Created(IssuedTokenResource::new(&token)?).into_response(),
        ApiLogin::Challenged(challenge) => {
            (StatusCode::ACCEPTED, Json(LoginChallengeResource::from(challenge))).into_response()
        }
    })
}

pub async fn destroy(actor: Actor, Extension(token): Extension<ApiToken>) -> laravel::Result<NoContent> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    RevokeApiTokenAction.handle(&actor, token.id).await?;

    Ok(NoContent)
}
