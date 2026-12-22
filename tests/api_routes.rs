//! Rules every JSON API route follows. See `.ai/rules/api.md`.

use laravel::testing::prelude::*;

const HANDLERS: &str = "app::http::handlers::api::";

#[laravel::test]
async fn every_api_route_that_changes_something_is_throttled(app: Application) {
    let changing: Vec<_> = app
        .routes()
        .iter()
        .filter(|route| route.handler.starts_with(HANDLERS))
        .filter(|route| !route.methods.iter().any(|method| method == "GET"))
        .collect();
    assert!(!changing.is_empty(), "found no API routes");

    let unthrottled: Vec<String> = changing
        .iter()
        .filter(|route| !route.middleware.iter().any(|name| name.contains("Throttle")))
        .map(|route| {
            format!(
                "{:?} {}: add a `Throttle` in src/routes/api.rs",
                route.methods, route.uri
            )
        })
        .collect();
    assert!(unthrottled.is_empty(), "{}", unthrottled.join("\n"));
}
