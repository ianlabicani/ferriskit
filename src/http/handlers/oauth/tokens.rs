//! Where an app trades its code, or its refresh token, for tokens (RFC 6749, sections 4.1.3 and 6).

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::config::domains::app_url;
use crate::features::connected_apps::{AppCredential, IssueAppTokensAction};
use crate::http::resources::oauth::{AppTokensResource, OAuthError};

/// Every field is optional, because a missing one is answered in OAuth's own words.
#[laravel::input]
#[validate(anyone)]
pub struct Exchange {
    grant_type: Option<String>,
    client_id: Option<String>,
    code: Option<String>,
    redirect_uri: Option<String>,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
    resource: Option<String>,
}

pub async fn store(Valid(sent): Valid<Exchange>) -> laravel::Result<Response> {
    let credential = match sent.credential() {
        Ok(credential) => credential,
        Err(error) => return Ok(error.into_response()),
    };
    let Some(client) = sent.client_id.as_deref().and_then(|id| Uuid::parse_str(id).ok()) else {
        return Ok(OAuthError::new("invalid_client", "Send the client_id you were registered with.").into_response());
    };

    let grant = IssueAppTokensAction.handle(client, credential).await?;

    match grant {
        Some(grant) => Ok(AppTokensResource::new(&grant)?.into_response()),
        None => Ok(OAuthError::new("invalid_grant", "The code or token is wrong, used, or expired.").into_response()),
    }
}

impl Exchange {
    fn credential(&self) -> Result<AppCredential<'_>, OAuthError> {
        let missing = |field: &str| OAuthError::new("invalid_request", format!("Send {field}."));
        let server = app_url(&laravel::config(), "/mcp");
        if self
            .resource
            .as_deref()
            .is_some_and(|resource| resource.trim_end_matches('/') != server)
        {
            return Err(OAuthError::new(
                "invalid_target",
                format!("Tokens here are for {server}."),
            ));
        }
        match self.grant_type.as_deref() {
            Some("authorization_code") => Ok(AppCredential::Code {
                code: self.code.as_deref().ok_or_else(|| missing("code"))?,
                redirect_uri: self.redirect_uri.as_deref().ok_or_else(|| missing("redirect_uri"))?,
                verifier: self.code_verifier.as_deref().ok_or_else(|| missing("code_verifier"))?,
            }),
            Some("refresh_token") => Ok(AppCredential::Refresh(
                self.refresh_token.as_deref().ok_or_else(|| missing("refresh_token"))?,
            )),
            _ => Err(OAuthError::new(
                "unsupported_grant_type",
                "Use authorization_code or refresh_token.",
            )),
        }
    }
}
