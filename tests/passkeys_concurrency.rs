//! A device and its copy answering at the same moment (Postgres). The second must wait for the first
//! and see how far the device has counted. It needs real commits, so its own database.

use std::sync::Arc;
use std::time::Duration;

use app::features::access_control::Actor;
use app::features::passkeys::{PasskeyPurpose, RegisterPasskeyAction, VerifyPasskeyAction};
use app::models::User;
use app::testing::on_database;
use laravel::cache;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{Application, db, task};
use serde_json::Value;
use tokio::sync::Notify;

fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

/// Puts a recorded ceremony back and returns what the browser answered (`tests/passkeys/support.rs`).
async fn begin(kind: &str, name: &str) -> laravel::Result<String> {
    let recording: Value = serde_json::from_str(include_str!("passkeys/recording.json"))?;
    let ceremony = &recording[name];
    cache::put(&format!("passkey:{kind}:{name}"), &ceremony["state"], 5.minutes()).await?;
    Ok(ceremony["answer"].to_string())
}

async fn answer(name: &str) -> laravel::Result<User> {
    let answer = begin("sign-in", name).await?;
    let (user, _) = VerifyPasskeyAction
        .handle(PasskeyPurpose::SignIn, name, &answer)
        .await?;
    Ok(user)
}

#[tokio::test]
async fn a_copy_cannot_answer_beside_the_device() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_passkeys_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_passkeys_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_passkeys_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let recording: Value = serde_json::from_str(include_str!("passkeys/recording.json"))?;
        let id: Uuid = serde_json::from_value(recording["user"].clone())?;
        let user = create!(User::factory() { id }).await?;
        let made = begin(&format!("registration:{id}"), "registration").await?;
        RegisterPasskeyAction
            .handle(&Actor::trusted(user), "registration", "Laptop", &made)
            .await?;

        let (locked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let first = task::spawn({
            let (locked, release) = (locked.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    let passed = answer("second").await?;
                    locked.notify_one();
                    release.notified().await;
                    Ok(passed)
                })
                .await
            }
        });
        locked.notified().await;
        let second = task::spawn(answer("first"));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!second.is_finished(), "the second answer waits for the first");
        release.notify_one();

        assert!(first.await?.is_ok());
        assert!(second.await?.is_err());
        Ok::<(), laravel::Error>(())
    })
    .await
}
