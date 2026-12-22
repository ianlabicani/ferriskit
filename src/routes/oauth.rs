use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use super::on;
use crate::config::domains::Domains;
use crate::http::handlers::oauth::{clients, metadata, tokens};

/// What apps call themselves, with no session and no CSRF token. The page a user sees is in
/// `web.rs`. See `.ai/rules/features/connected-apps.md`.
pub fn routes(route: &mut Router, domains: &Domains) {
    on(route, domains.split().map(|(_, app)| app), |route| {
        route.get("/.well-known/oauth-protected-resource", metadata::resource);
        route.get("/.well-known/oauth-protected-resource/mcp", metadata::resource);
        route.get("/.well-known/oauth-authorization-server", metadata::server);

        route
            .post("/oauth/register", clients::store)
            .middleware(Throttle::per_minute(10).bucket("oauth-register"));
        route
            .post("/oauth/token", tokens::store)
            .middleware(Throttle::per_minute(60).bucket("oauth-token"));
    });
}
