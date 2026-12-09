use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::errors::{domain_error, expired_page};
use crate::features::access_control::AccessControlError;
use crate::features::mailbox::{self, MailboxTransport};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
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
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
