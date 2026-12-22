use laravel::prelude::*;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::http::resources::UserResource;

pub async fn show(actor: Actor) -> laravel::Result<Json<UserResource>> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let permissions = actor.permissions().await?;

    Ok(Json(UserResource::new(actor.user(), &permissions)))
}
