//! What only a database with real commits can show: seeding a public server, and a migration that fills
//! in old rows.

use app::features::connected_apps::{
    AppClient, AppGrant, DeleteEndedAppGrantsAction, DeleteUnapprovedAppClientsAction,
};
use app::models::User;
use app::testing::on_database;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{Application, db};

fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

#[tokio::test]
async fn a_public_server_gets_no_test_user() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_staging WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_staging").statement().await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;
    let staging = app::testing::environment().with_envs([
        ("APP_ENV", "staging"),
        ("SUPER_ADMIN_EMAIL", "root@example.com"),
        ("SUPER_ADMIN_PASSWORD", "a-password-of-its-own"),
    ]);
    let app = on_database(staging, "ferriskit_staging").create();
    app.command("migrate").await.assert_successful();

    app.command("db:seed").await.assert_successful();

    app.scope(async || {
        let emails: Vec<String> = User::query().get().await?.into_iter().map(|user| user.email).collect();
        assert_eq!(emails, ["root@example.com"]);
        Ok::<(), laravel::Error>(())
    })
    .await
}

#[tokio::test]
async fn an_app_approved_before_approvals_were_noted_is_kept() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_backfill WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_backfill").statement().await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;
    let app = app_on("ferriskit_backfill");
    app.command("migrate").await.assert_successful();
    let client = app
        .scope(async || {
            let client = AppGrant::factory().create().await?.app_client_id;
            assert!(AppClient::find_or_fail(client).await?.approved_at.is_none());
            db::query!("DELETE FROM migrations WHERE migration LIKE '%mark_apps_with_an_approval_as_approved'")
                .statement()
                .await?;
            Ok::<_, laravel::Error>(client)
        })
        .await?;

    app.command("migrate").await.assert_successful();

    app.travel((365 * 24).hours());
    app.scope(async || {
        DeleteEndedAppGrantsAction.handle().await?;
        DeleteUnapprovedAppClientsAction.handle().await?;
        assert_eq!(AppGrant::query().count().await?, 0);
        assert!(AppClient::find(client).await?.is_some());
        Ok::<(), laravel::Error>(())
    })
    .await
}
