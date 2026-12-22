//! Tells password managers where users add and manage passkeys
//! (<https://w3c.github.io/webappsec-passkey-endpoints/>).

use laravel::prelude::*;

use crate::config::domains::app_url;
use crate::http::resources::PasskeyEndpointsResource;

pub async fn show() -> Json<PasskeyEndpointsResource> {
    let page = app_url(&laravel::config(), "/settings/passkeys");

    Json(PasskeyEndpointsResource {
        enroll: page.clone(),
        manage: page,
    })
}
