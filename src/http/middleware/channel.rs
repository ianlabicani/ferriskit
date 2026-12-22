use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Puts where the request came from (`web`, `api`, or `mcp`) on every line it logs, so an Action's
/// "Role created" says which without the Action knowing. `ApiTokenGuard` adds the token's id.
#[middleware]
pub async fn record_channel(request: Request, next: Next) -> Response {
    let channel = match request.path().trim_start_matches('/').split('/').next() {
        Some("api") => "api",
        Some("mcp") => "mcp",
        _ => "web",
    };
    laravel::context::add("channel", channel);

    next.run(request).await
}
