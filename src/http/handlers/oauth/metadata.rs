//! How an app finds the sign-in (RFC 9728 and RFC 8414).

use laravel::prelude::*;

use super::SCOPE;
use crate::config::domains::app_url;
use crate::http::resources::oauth::{AuthorizationServerResource, ProtectedResource};

/// What `/mcp` accepts, and who issues it.
pub async fn resource() -> Json<ProtectedResource> {
    let config = laravel::config();
    Json(ProtectedResource {
        resource: app_url(&config, "/mcp"),
        authorization_servers: vec![app_url(&config, "")],
        scopes_supported: vec![SCOPE],
        bearer_methods_supported: vec!["header"],
    })
}

pub async fn server() -> Json<AuthorizationServerResource> {
    let config = laravel::config();
    Json(AuthorizationServerResource {
        issuer: app_url(&config, ""),
        authorization_endpoint: app_url(&config, "/oauth/authorize"),
        token_endpoint: app_url(&config, "/oauth/token"),
        registration_endpoint: app_url(&config, "/oauth/register"),
        scopes_supported: vec![SCOPE],
        response_types_supported: vec!["code"],
        grant_types_supported: vec!["authorization_code", "refresh_token"],
        code_challenge_methods_supported: vec!["S256"],
        token_endpoint_auth_methods_supported: vec!["none"],
        authorization_response_iss_parameter_supported: true,
    })
}
