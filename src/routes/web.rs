use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::settings::{permissions, roles, users};
use crate::http::handlers::{dashboard, email_verifications, registrations, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
    });

    route.middleware(Authenticate).group(|route| {
        route.delete("/logout", sessions::destroy);

        route.get("/verify-email", email_verifications::show);
        route
            .post("/verify-email", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verifications::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.prefix("/settings").group(|route| {
                route.get("/roles", roles::index);
                route.post("/roles", roles::store);
                route.patch("/roles/{role}", roles::update);
                route.delete("/roles/{role}", roles::destroy);
                route.get("/roles/{role}/permissions", roles::permissions::edit);
                route.put("/roles/{role}/permissions", roles::permissions::update);

                route.get("/users", users::index);
                route.put("/users/{user}/roles", users::roles::update);

                route.get("/permissions", permissions::index);
                route.post("/permissions", permissions::store);
                route.patch("/permissions/{permission}", permissions::update);
                route.delete("/permissions/{permission}", permissions::destroy);
            });
        });

    route.fallback(async || laravel::abort(404));
}
