//! Apps register themselves (RFC 7591), so a user never has to copy an id between two sites.

use laravel::http::Created;
use laravel::prelude::*;
use serde_json::Value;

use crate::features::connected_apps::{RedirectUri, RegisterAppClientAction};
use crate::http::resources::oauth::{OAuthError, RegisteredClientResource};

const MAX_REDIRECT_URIS: usize = 10;
const MAX_NAME: usize = 100;

/// Anyone may register an app that is answered at a trusted address: it gains nothing until a user approves it.
pub async fn store(Json(body): Json<Value>) -> laravel::Result<Response> {
    let Some(redirect_uris) = redirect_uris(&body["redirect_uris"]) else {
        return Ok(OAuthError::new(
            "invalid_redirect_uri",
            "Send 1 to 10 redirect_uris, each on this computer or at a site trusted here. This server's owner can add one to TRUSTED_APPS.",
        )
        .into_response());
    };

    let client = RegisterAppClientAction
        .handle(&name(&body["client_name"]), &redirect_uris)
        .await?;

    Ok(Created(RegisteredClientResource::from(&client)).into_response())
}

fn redirect_uris(sent: &Value) -> Option<Vec<String>> {
    let sent = sent
        .as_array()
        .filter(|sent| (1..=MAX_REDIRECT_URIS).contains(&sent.len()))?;
    sent.iter()
        .map(|uri| {
            uri.as_str()
                .filter(|uri| RedirectUri::parse(uri).is_some_and(|uri| uri.is_trusted()))
                .map(String::from)
        })
        .collect()
}

/// The name on one short line, without characters that could hide or reorder it on the consent page.
fn name(sent: &Value) -> String {
    let name: String = sent
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || c.is_ascii_punctuation())
        .take(MAX_NAME)
        .collect();
    match name.trim() {
        "" => "An unnamed app".to_string(),
        name => name.to_string(),
    }
}
