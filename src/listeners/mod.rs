use laravel::event::{Event, listener};

use crate::events::{ExampleEvent, PasswordNoLongerEnough};
use crate::features::accounts::RevokeAllApiTokensAction;
use crate::features::connected_apps::DisconnectAllAppsAction;
use crate::features::passkeys::DeleteAllPasskeysAction;
use crate::features::two_factor::RestoreCodeTriesAction;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

// These run `at_dispatch`, inside the transaction that changes the password or turns two-factor on, so
// that change happens only if they all succeed.

#[listener(at_dispatch)]
pub async fn revoke_api_tokens(event: Event<PasswordNoLongerEnough>) -> laravel::Result<()> {
    RevokeAllApiTokensAction.handle(&event.user).await
}

#[listener(at_dispatch)]
pub async fn disconnect_apps(event: Event<PasswordNoLongerEnough>) -> laravel::Result<()> {
    DisconnectAllAppsAction.handle(&event.user).await
}

#[listener(at_dispatch)]
pub async fn delete_passkeys(event: Event<PasswordNoLongerEnough>) -> laravel::Result<()> {
    DeleteAllPasskeysAction.handle(&event.user).await
}

#[listener(at_dispatch)]
pub async fn restore_code_tries(event: Event<PasswordNoLongerEnough>) -> laravel::Result<()> {
    RestoreCodeTriesAction.handle(&event.user).await
}
