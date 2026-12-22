use laravel::Application;
use laravel::config::database::Source;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    base().refresh_database()
}

/// The testing environment without `refresh_database`, for the rare test that needs real commits
/// across connections, such as `tests/access_control_concurrency.rs`. It connects to a database that
/// does not exist until the test calls [`on_database`], so it can never write to the one in `.env`.
pub fn environment() -> ApplicationBuilder {
    on_database(base(), "choose-a-database-with-on_database")
}

/// The same database server, with another database on it.
pub fn on_database(builder: ApplicationBuilder, database: &'static str) -> ApplicationBuilder {
    builder.with_config(move |config, _| {
        let default = config.database.default.clone();
        let connection = config.database.connections.get_mut(&default);
        if let Some(Source::Url(url)) = connection.map(|connection| &mut connection.source) {
            let (base, query) = url
                .split_once('?')
                .map_or((url.as_str(), ""), |(base, query)| (base, query));
            let server = base.rsplit_once('/').map_or(base, |(server, _)| server);
            let separator = if query.is_empty() { "" } else { "?" };
            *url = format!("{server}/{database}{separator}{query}");
        }
    })
}

fn base() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("APP_DOMAIN", ""),
        ("APP_URL", "http://localhost:8000"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("PUBLIC_DOMAIN", ""),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}
