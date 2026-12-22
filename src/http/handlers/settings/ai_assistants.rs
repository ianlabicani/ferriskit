//! How to connect an AI assistant, and the apps the user has connected.

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::config::domains::{app_url, public_url};
use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::connected_apps::ConnectedAppListQuery;
use crate::http::props::{AiAssistantsEditProps, ConnectedAppRow};

pub async fn edit(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let apps = ConnectedAppListQuery.handle(&actor).await?;

    let config = laravel::config();
    Ok(inertia::render(
        "Settings/AiAssistants",
        AiAssistantsEditProps {
            mcp_url: app_url(&config, "/mcp"),
            public_mcp_url: public_url(&config, "/mcp/public"),
            connected_apps: apps.iter().map(ConnectedAppRow::from).collect(),
        },
    ))
}
