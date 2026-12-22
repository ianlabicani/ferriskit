use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use super::on;
use crate::config::domains::Domains;
use crate::http::guards::ApiTokenGuard;
use crate::http::mcp;

/// No session and no CSRF: AI clients send a bearer token. See `.ai/rules/mcp.md`.
pub fn routes(route: &mut Router, domains: &Domains) {
    let split = domains.split();
    on(route, split.map(|(_, app)| app), |route| {
        route
            .post("/mcp", mcp::app_server)
            .middleware(Authenticate::via::<ApiTokenGuard>())
            .middleware(RequireVerifiedEmail)
            .middleware(Throttle::per_minute(120).bucket("mcp"));
    });

    on(route, split.map(|(public, _)| public), |route| {
        route
            .post("/mcp/public", mcp::public_server)
            .middleware(Throttle::per_minute(30).bucket("mcp-public"));
    });
}
