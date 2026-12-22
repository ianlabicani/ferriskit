use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, db, inertia, model};

use crate::config::slow_queries::SlowQueries;
use crate::errors::{domain_error, expired_page};
use crate::features::access_control::AccessControlError;
use crate::features::mailbox::{self, MailboxTransport};
use crate::http::middleware::{HandleInertiaRequests, add_security_headers};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            // The dev mailbox stores email instead of sending it, so it exists only locally.
            if mailbox::is_enabled(config) {
                config.mail.add_mailer("mailbox", MailerConfig::custom("mailbox"));
            }
        })
        .with_services(|app| {
            app.mail().extend("mailbox", async |_, _| Ok(MailboxTransport));
            if app.config().app.env.is_production() {
                app.instance(PasswordRule::min(12).letters().mixed_case().numbers().symbols());
            }
        })
        .booted(async |app| {
            log_slow_queries(app.config().section::<SlowQueries>().threshold_ms);
            Ok(())
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            errors.render(domain_error::<AccessControlError>);
            errors.render(expired_page);
        })
        .with_middleware(|middleware, _| {
            middleware.append(add_security_headers);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// The log leaves out the bindings, which may hold personal data.
fn log_slow_queries(threshold_ms: i64) {
    if threshold_ms == 0 {
        return;
    }
    db::listen(move |query| {
        if query.elapsed > threshold_ms.milliseconds() {
            tracing::warn!(
                connection = %query.connection,
                sql = %query.sql,
                elapsed = %query.elapsed,
                location = %query.location,
                "Slow query",
            );
        }
    });
}

pub fn create() -> Application {
    configure().create()
}
