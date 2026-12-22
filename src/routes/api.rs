use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokenGuard;
use crate::http::handlers::api::v1::{
    current_user, email_verifications, password_resets, registrations, sessions, tokens, two_factor_challenges,
};

/// Every route that changes something is throttled (`tests/api_routes.rs`); see `.ai/rules/api.md`.
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1").group(|route| {
        route
            .middleware(Authenticate::via::<ApiTokenGuard>().optional())
            .group(|route| {
                route
                    .post("/login", sessions::store)
                    .middleware(Throttle::per_minute(30).bucket("api-login"));
                route
                    .post("/two-factor-challenge", two_factor_challenges::store)
                    .middleware(Throttle::per_minute(30).bucket("api-login"));
                route
                    .post("/register", registrations::store)
                    .middleware(Throttle::per_minute(5).bucket("register"));
                route
                    .post("/forgot-password", password_resets::store)
                    .middleware(Throttle::per_minute(5).bucket("password-reset"));
                route
                    .post("/reset-password", password_resets::update)
                    .middleware(Throttle::per_minute(5).bucket("password-reset"));
            });

        route
            .middleware(Authenticate::via::<ApiTokenGuard>())
            .middleware(Throttle::per_minute(120).bucket("api"))
            .group(|route| {
                route.delete("/logout", sessions::destroy);
                route.get("/user", current_user::show);
                route.get("/tokens", tokens::index);
                route.post("/tokens", tokens::store);
                route.delete("/tokens/{token}", tokens::destroy);
                route
                    .post("/verify-email", email_verifications::store)
                    .middleware(Throttle::per_minute(6).bucket("verification-resend"));
            });
    });
}
