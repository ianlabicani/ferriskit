//! What the OAuth server sends apps, in the shapes its RFCs give.

use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::features::connected_apps::{ACCESS_TOKEN_MINUTES, AppClient, AppGrant};
use crate::http::handlers::oauth::SCOPE;

#[derive(Serialize)]
pub struct ProtectedResource {
    pub resource: String,
    pub authorization_servers: Vec<String>,
    pub scopes_supported: Vec<&'static str>,
    pub bearer_methods_supported: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct AuthorizationServerResource {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: String,
    pub scopes_supported: Vec<&'static str>,
    pub response_types_supported: Vec<&'static str>,
    pub grant_types_supported: Vec<&'static str>,
    pub code_challenge_methods_supported: Vec<&'static str>,
    pub token_endpoint_auth_methods_supported: Vec<&'static str>,
    pub authorization_response_iss_parameter_supported: bool,
}

/// A registered app. It gets no password of its own: PKCE proves each request.
#[derive(Serialize)]
pub struct RegisteredClientResource {
    pub client_id: Uuid,
    pub client_id_issued_at: i64,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
    pub grant_types: Vec<&'static str>,
    pub response_types: Vec<&'static str>,
    pub token_endpoint_auth_method: &'static str,
    pub scope: &'static str,
}

impl From<&AppClient> for RegisteredClientResource {
    fn from(client: &AppClient) -> Self {
        Self {
            client_id: client.id,
            client_id_issued_at: client.created_at.as_second(),
            client_name: client.name.clone(),
            redirect_uris: client.redirect_uris.to_vec(),
            grant_types: vec!["authorization_code", "refresh_token"],
            response_types: vec!["code"],
            token_endpoint_auth_method: "none",
            scope: SCOPE,
        }
    }
}

#[derive(Serialize)]
pub struct AppTokensResource {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub refresh_token: Option<String>,
    pub scope: &'static str,
}

impl AppTokensResource {
    pub fn new(grant: &AppGrant) -> laravel::Result<Self> {
        Ok(Self {
            access_token: grant.access_token()?,
            token_type: "Bearer",
            expires_in: ACCESS_TOKEN_MINUTES * 60,
            refresh_token: grant.refresh_token()?,
            scope: SCOPE,
        })
    }
}

impl IntoResponse for AppTokensResource {
    fn into_response(self) -> Response {
        Json(self).with_header("cache-control", "no-store")
    }
}

/// A refusal in OAuth's words (RFC 6749, 5.2), answered with 400.
#[derive(Serialize)]
pub struct OAuthError {
    error: &'static str,
    error_description: String,
}

impl OAuthError {
    pub fn new(error: &'static str, description: impl Into<String>) -> Self {
        Self {
            error,
            error_description: description.into(),
        }
    }
}

impl IntoResponse for OAuthError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(self)).with_header("cache-control", "no-store")
    }
}
