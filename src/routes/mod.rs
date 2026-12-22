pub mod api;
pub mod channels;
pub mod mcp;
pub mod oauth;
pub mod web;

use laravel::routing::Router;

/// Registers `routes` on `domain`, or on every host when the domains are not split
/// (`src/config/domains.rs`).
pub fn on(route: &mut Router, domain: Option<&str>, routes: impl FnOnce(&mut Router)) {
    match domain {
        Some(domain) => {
            route.domain(domain).group(routes);
        }
        None => routes(route),
    }
}
