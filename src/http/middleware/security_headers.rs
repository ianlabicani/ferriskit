use laravel::axum::http::{HeaderMap, HeaderValue};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// The Content-Security-Policy covers only framing, the base URL, and plugins: a script policy
/// needs a nonce on every inline script and depends on the third parties an app loads.
const HEADERS: [(&str, &str); 4] = [
    (
        "content-security-policy",
        "base-uri 'self'; frame-ancestors 'none'; object-src 'none'",
    ),
    ("permissions-policy", "camera=(), geolocation=(), microphone=()"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
    ("x-frame-options", "DENY"),
];

/// Adds the browser protections every response should have, keeping a header the response already
/// set. Laravel's own `SecurityHeaders` adds `X-Content-Type-Options`.
#[middleware]
pub async fn add_security_headers(request: Request, next: Next) -> Response {
    // Browsers remember this and refuse plain HTTP for the host, so it covers this host only, for
    // a year. Subdomains and preloading are for the app to opt into.
    let strict_transport = request.is_secure() && laravel::config().app.env.is_production();
    let mut response = next.run(request).await;

    let headers = response.headers_mut();
    for (name, value) in HEADERS {
        add(headers, name, value);
    }
    if strict_transport {
        add(headers, "strict-transport-security", "max-age=31536000");
    }
    response
}

fn add(headers: &mut HeaderMap, name: &'static str, value: &'static str) {
    if !headers.contains_key(name) {
        headers.insert(name, HeaderValue::from_static(value));
    }
}
