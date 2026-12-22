use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::config::domains::app_url;
use crate::features::accounts::{ApiTokenByBearerQuery, RecordApiTokenUseAction};
use crate::features::connected_apps::{AppGrantByAccessTokenQuery, RecordAppUseAction};
use crate::http::handlers::oauth::SCOPE;
use crate::models::User;

/// Signs an API request in by its `Authorization: Bearer` token. See `.ai/rules/api.md`.
#[singleton]
pub struct ApiTokenGuard;

impl RequestGuard for ApiTokenGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(bearer) = request.bearer_token() else {
            return Ok(None);
        };
        // A guest, not an error: a client whose token expired must still be able to log in.
        let Some((mut token, owner)) = ApiTokenByBearerQuery.handle(bearer).await? else {
            return Ok(None);
        };
        RecordApiTokenUseAction.handle(&mut token).await?;
        laravel::context::add("api_token", token.id);
        // For `logout`, which revokes the token the request came with.
        request.extensions_mut().insert(token);
        Ok(Some(owner))
    }
}

/// Signs an MCP client in by an API token, or by the access token of an app the user connected. A
/// client with neither is told where to sign in (RFC 9728), which is how it finds the OAuth server.
#[singleton]
pub struct McpGuard;

impl RequestGuard for McpGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        if let Some(owner) = ApiTokenGuard.user(request).await? {
            return Ok(Some(owner));
        }
        if let Some(bearer) = request.bearer_token()
            && let Some((mut grant, owner)) = AppGrantByAccessTokenQuery.handle(bearer).await?
        {
            RecordAppUseAction.handle(&mut grant).await?;
            // The id, not the name, which is only what the app calls itself.
            laravel::context::add("app_client", grant.app_client_id);
            return Ok(Some(owner));
        }
        let metadata = app_url(&laravel::config(), "/.well-known/oauth-protected-resource/mcp");
        let challenge = format!(r#"Bearer resource_metadata="{metadata}", scope="{SCOPE}""#);
        Err(laravel::abort(401).with_header("WWW-Authenticate", challenge))
    }
}
