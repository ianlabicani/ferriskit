//! Disconnecting an app the user approved.

use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::connected_apps::DisconnectAppAction;
use crate::http::props::Toast;

pub async fn destroy(actor: Actor, Params(client): Params<Uuid>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    DisconnectAppAction.handle(&actor, client).await?;

    inertia::flash("toast", Toast::success("App disconnected."))?;
    Ok(Redirect::back())
}
