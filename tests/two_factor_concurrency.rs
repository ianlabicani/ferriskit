//! One recovery code sent twice at the same moment (Postgres). The second must wait for the first and
//! see that it was used. It needs real commits, so its own database.

use std::sync::Arc;
use std::time::Duration;

use app::features::two_factor::{Authenticator, PassTwoFactorChallengeAction, ProvenPassword, TwoFactorAnswer};
use app::models::User;
use app::testing::on_database;
use laravel::testing::prelude::*;
use laravel::{Application, db, task};
use tokio::sync::Notify;

fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

async fn answer(user: User) -> laravel::Result<Option<User>> {
    let answer = TwoFactorAnswer::RecoveryCode("first-code".to_string());
    PassTwoFactorChallengeAction
        .handle(&ProvenPassword::of(&user)?, &answer)
        .await
}

#[tokio::test]
async fn one_recovery_code_never_signs_in_twice() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_two_factor_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_two_factor_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_two_factor_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let user = User::find_or_fail(Authenticator::factory().create().await?.user_id).await?;

        let (locked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let first = task::spawn({
            let (user, locked, release) = (user.clone(), locked.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    let passed = answer(user).await?;
                    locked.notify_one();
                    release.notified().await;
                    Ok(passed)
                })
                .await
            }
        });
        locked.notified().await;
        let second = task::spawn(answer(user));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!second.is_finished(), "the second answer waits for the first");
        release.notify_one();

        assert!(first.await??.is_some());
        assert!(second.await?.is_err());
        Ok::<(), laravel::Error>(())
    })
    .await
}
