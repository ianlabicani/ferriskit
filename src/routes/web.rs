use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::settings::{permissions, roles, users};
use crate::http::handlers::{dashboard, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.delete("/logout", sessions::destroy);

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
