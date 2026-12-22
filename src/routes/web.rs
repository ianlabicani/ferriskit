use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use super::on;
use crate::config::domains::Domains;
use crate::http::handlers::settings::{
    ai_assistants, api_tokens, connected_apps, passkeys, password, permissions, profile, recovery_codes, roles,
    two_factor, users,
};
use crate::http::handlers::{
    dashboard, email_verifications, mailbox, oauth, passkey_confirmations, passkey_endpoints, passkey_sessions,
    password_confirmations, password_resets, registrations, sessions, two_factor_challenges, welcome,
};
use crate::http::password_confirmation::require_password_confirmation;

pub fn routes(route: &mut Router, domains: &Domains) {
    let split = domains.split();
    on(route, split.map(|(public, _)| public), |route| {
        route.get("/", welcome::show);
    });
    on(route, split.map(|(_, app)| app), |route| {
        if split.is_some() {
            route.redirect("/", "/dashboard");
        }
        app_routes(route);
    });

    route.fallback(async || laravel::abort(404));
}

fn app_routes(route: &mut Router) {
    // Registered everywhere so the route helpers don't depend on the environment; unless the
    // mailbox is enabled, MailboxPolicy answers 404.
    route.get("/dev/mailbox", mailbox::index);
    route.get("/dev/mailbox/{mailbox_message}", mailbox::show);

    route.get("/.well-known/passkey-endpoints", passkey_endpoints::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(30).bucket("login"));

        route.get("/two-factor-challenge", two_factor_challenges::create);
        route
            .post("/two-factor-challenge", two_factor_challenges::store)
            .middleware(Throttle::per_minute(30).bucket("login"));

        route
            .middleware(Throttle::per_minute(10).bucket("passkey"))
            .group(|route| {
                route.get("/passkeys/login", passkey_sessions::create);
                route.post("/passkeys/login", passkey_sessions::store);
            });

        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
    });

    // Open to signed-in users too, whom the email about a security change sends here.
    route.get("/forgot-password", password_resets::create);
    route
        .post("/forgot-password", password_resets::store)
        .middleware(Throttle::per_minute(5).bucket("password-reset"));
    route.get("/reset-password/{token}", password_resets::edit);
    route.post("/reset-password", password_resets::update);

    route.middleware(Authenticate).group(|route| {
        route.delete("/logout", sessions::destroy);

        route.get("/verify-email", email_verifications::show);
        route
            .post("/verify-email", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verifications::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/confirm-password", password_confirmations::create);
        route
            .post("/confirm-password", password_confirmations::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirmation"));

        route
            .middleware(Throttle::per_minute(10).bucket("passkey"))
            .group(|route| {
                route.get("/passkeys/confirm", passkey_confirmations::create);
                route.post("/passkeys/confirm", passkey_confirmations::store);
            });

        // Reachable unverified, so a mistyped email can be fixed or the account closed.
        route.get("/settings/profile", profile::edit);
        // Both check the password, so they are as open to guessing as confirming it is.
        route
            .patch("/settings/profile", profile::update)
            .middleware(Throttle::per_minute(6).bucket("password-confirmation"));
        route
            .delete("/settings/profile", profile::destroy)
            .middleware(Throttle::per_minute(6).bucket("password-confirmation"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            // An approval outlives the browser it was given in, so it needs the password too.
            route.middleware(require_password_confirmation).group(|route| {
                route.get("/oauth/authorize", oauth::authorizations::create);
                route
                    .post("/oauth/authorize", oauth::authorizations::store)
                    .middleware(Throttle::per_minute(30).bucket("app-approval"));
            });
            route.delete("/oauth/authorize", oauth::authorizations::destroy);

            route.prefix("/settings").group(|route| {
                route.get("/password", password::edit);
                route
                    .put("/password", password::update)
                    // By the hour too, because each change ends the owner's unused reset link.
                    .middleware(
                        Throttle::per_minute(6)
                            .and(Limit::per_hour(10))
                            .bucket("password-update"),
                    );

                route.middleware(require_password_confirmation).group(|route| {
                    route.get("/two-factor", two_factor::edit);
                    route.post("/two-factor", two_factor::store);
                    route
                        .put("/two-factor", two_factor::update)
                        .middleware(Throttle::per_minute(6).bucket("two-factor-confirm"));
                    route.delete("/two-factor", two_factor::destroy);
                    route.get("/passkeys", passkeys::edit);
                    route
                        .middleware(Throttle::per_minute(10).bucket("passkey"))
                        .group(|route| {
                            route.get("/passkeys/create", passkeys::create);
                            route.post("/passkeys", passkeys::store);
                        });
                    route.delete("/passkeys/{passkey}", passkeys::destroy);
                    route.post("/recovery-codes", recovery_codes::store);
                    route.get("/api-tokens", api_tokens::index);
                    route
                        .post("/api-tokens", api_tokens::store)
                        .middleware(Throttle::per_minute(6).bucket("api-token-create"));
                });

                route.get("/ai-assistants", ai_assistants::edit);
                route.delete("/connected-apps/{client}", connected_apps::destroy);

                route.delete("/api-tokens/{token}", api_tokens::destroy);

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
}
