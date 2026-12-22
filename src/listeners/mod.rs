use laravel::auth::events::PasswordReset;
use laravel::event::{Event, listener};

use crate::events::ExampleEvent;
use crate::features::accounts::RevokeAllApiTokensAction;
use crate::features::connected_apps::DisconnectAllAppsAction;
use crate::features::passkeys::DeleteAllPasskeysAction;
use crate::models::User;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// Whoever knew the old password may have made tokens with it.
#[listener]
pub async fn revoke_api_tokens(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    RevokeAllApiTokensAction.handle(&event.user).await
}

/// Whoever knew the old password may have connected an app with it.
#[listener]
pub async fn disconnect_apps(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    DisconnectAllAppsAction.handle(&event.user).await
}

/// Whoever knew the old password may have added a passkey with it.
#[listener]
pub async fn delete_passkeys(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    DeleteAllPasskeysAction.handle(&event.user).await
}
