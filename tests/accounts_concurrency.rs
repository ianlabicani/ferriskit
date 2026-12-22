//! An API login that checked the old password while it was being reset (Postgres). The login must wait
//! for the reset, see that the password changed, and get no token. It needs real commits, so its own
//! database.

use std::sync::Arc;
use std::time::Duration;

use app::events::PasswordNoLongerEnough;
use app::features::accounts::{ApiToken, CreateApiTokenAction};
use app::models::User;
use app::testing::on_database;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::{Application, db, event, task};
use tokio::sync::Notify;

fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

#[tokio::test]
async fn a_login_during_a_reset_leaves_no_token() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_accounts_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_accounts_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_accounts_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let checked = User::factory().create().await?;

        let (revoked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let reset = task::spawn({
            let (mut user, revoked, release) = (checked.clone(), revoked.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    update!(user {
                        password: laravel::hash::make("brand-new-secret").await?
                    })
                    .await?;
                    event::dispatch(PasswordNoLongerEnough { user: user.clone() }).await?;
                    revoked.notify_one();
                    release.notified().await;
                    Ok::<_, laravel::Error>(())
                })
                .await
            }
        });
        revoked.notified().await;
        let login = task::spawn(async move { CreateApiTokenAction.handle(&checked, "Thief").await });
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!login.is_finished(), "the login waits for the reset");
        release.notify_one();

        reset.await??;
        assert!(login.await?.is_err());
        assert_eq!(ApiToken::query().count().await?, 0);
        Ok::<(), laravel::Error>(())
    })
    .await
}
