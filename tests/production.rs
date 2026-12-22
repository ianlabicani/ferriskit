use laravel::config::database::Source;
use laravel::testing::prelude::*;

const POLICY: &str = "base-uri 'self'; frame-ancestors 'none'; object-src 'none'";

/// Laravel refuses to refresh the database in production, so these tests use only routes that never
/// query it.
fn production() -> Application {
    app::testing::environment()
        .with_envs([("APP_ENV", "production"), ("APP_DEBUG", "false")])
        .create()
}

#[laravel::test]
async fn every_response_carries_the_browser_protections(app: Application) {
    for uri in ["/", "/api/version", "/missing", "/api/missing", "/robots.txt"] {
        app.get(uri)
            .await
            .assert_header("Content-Security-Policy", POLICY)
            .assert_header("Permissions-Policy", "camera=(), geolocation=(), microphone=()")
            .assert_header("Referrer-Policy", "strict-origin-when-cross-origin")
            .assert_header("X-Content-Type-Options", "nosniff")
            .assert_header("X-Frame-Options", "DENY")
            .assert_header_missing("Strict-Transport-Security");
    }
}

#[laravel::test(app = production)]
async fn production_pins_https_only_on_secure_requests(app: Application) {
    app.get("https://localhost/api/version")
        .await
        .assert_header("Strict-Transport-Security", "max-age=31536000");
    app.get("http://localhost/api/version")
        .await
        .assert_header_missing("Strict-Transport-Security");
}

async fn reset_with_a_common_password(app: &Application) -> laravel::testing::TestResponse {
    app.post("/reset-password")
        .from("/reset-password/token")
        .form([
            ("token", "token"),
            ("email", "ada@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
}

#[laravel::test(app = production)]
async fn production_requires_a_strong_password(app: Application) {
    reset_with_a_common_password(&app)
        .await
        .assert_redirect_back_with_errors(&["password"]);
}

#[laravel::test]
async fn elsewhere_a_simple_password_is_enough(app: Application) {
    reset_with_a_common_password(&app)
        .await
        .assert_redirect_back_with_errors(&["email"]);
}

#[laravel::test(app = production)]
async fn a_test_without_its_own_database_reaches_none(_app: Application) {
    let config = laravel::config();
    let Source::Url(url) = &config.database.connections[&config.database.default].source else {
        panic!("the test database is configured by URL");
    };

    assert!(url.contains("/choose-a-database-with-on_database"));
}
