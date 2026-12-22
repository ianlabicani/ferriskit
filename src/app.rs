use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, db, inertia, model};

use crate::config::domains::Domains;
use crate::config::proxies::Proxies;
use crate::config::slow_queries::SlowQueries;
use crate::config::trusted_apps::TrustedApps;
use crate::errors::{domain_error, expired_page};
use crate::features::access_control::AccessControlError;
use crate::features::mailbox::{self, MailboxTransport};
use crate::features::passkeys::PasskeyError;
use crate::features::two_factor::TwoFactorError;
use crate::http::fonts::font_tags;
use crate::http::middleware::{HandleInertiaRequests, add_security_headers, record_channel};
use crate::http::passkey_session::end_without_passkey;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            // Set here, not in `.env`, so no server can be left without it.
            config.session.encrypt = true;
            // The dev mailbox stores email instead of sending it, so it exists only locally.
            if mailbox::is_enabled(config) {
                config.mail.add_mailer("mailbox", MailerConfig::custom("mailbox"));
            }
        })
        .with_services(|app| {
            // Read now, so a mistyped entry stops the app from starting instead of failing a sign-in.
            app.config().section::<TrustedApps>().listed();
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
        .with_routing(|routing, config| {
            let domains = config.section::<Domains>().clone();
            let (web, api, mcp, oauth) = (domains.clone(), domains.clone(), domains.clone(), domains);
            routing
                .web(move |route| routes::web::routes(route, &web))
                .api(move |route| routes::on(route, api.split().map(|(_, app)| app), routes::api::routes))
                .routes(move |route| routes::mcp::routes(route, &mcp))
                .routes(move |route| routes::oauth::routes(route, &oauth))
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_views(|views, config| {
            let app = config.app.clone();
            views.minijinja(move |environment| {
                let app = app.clone();
                environment.add_function("fonts", move || font_tags(&app));
            });
        })
        .with_errors(|errors, _| {
            errors.render(domain_error::<AccessControlError>);
            errors.render(domain_error::<PasskeyError>);
            errors.render(domain_error::<TwoFactorError>);
            errors.render(expired_page);
        })
        .with_middleware(|middleware, config| {
            if let Some((public, app)) = config.section::<Domains>().split() {
                middleware.trust_hosts([public, app]);
            }
            // Left alone when none are named, because Laravel Cloud's proxy is trusted by default. A
            // mistyped one stops the app from starting.
            let proxies = config.section::<Proxies>().trusted();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }
            middleware.append(add_security_headers);
            middleware.append(record_channel);
            middleware.web(|web| {
                web.append(end_without_passkey);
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
