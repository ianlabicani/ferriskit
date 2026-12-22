//! FerrisKit relies on a model hook joining the transaction its caller opened: an invariant that
//! counts or locks rows from a hook must see, and roll back with, the Action's other writes.

use app::models::User;
use laravel::db;
use laravel::model::{Draft, Hooks, create, model};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const MARKER: &str = "hook-marker@example.test";

#[model(table = "users", hooks)]
struct Probe {
    id: Uuid,
    name: String,
    email: String,
    password: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Hooks for Probe {
    async fn creating(_probe: &mut Draft<Self>) -> laravel::Result<()> {
        create!(User {
            name: "marker",
            email: MARKER,
            password: "password",
        })
        .await?;

        Ok(())
    }
}

async fn create_probe() -> laravel::Result<Probe> {
    create!(Probe {
        name: "probe",
        email: "probe@example.test",
        password: "unused",
    })
    .await
}

#[laravel::test]
async fn a_hook_write_commits_with_its_model(app: Application) {
    create_probe().await.unwrap();

    app.assert_database_has("users", json!({ "email": MARKER })).await;
}

#[laravel::test]
async fn a_hook_write_rolls_back_with_the_callers_transaction(app: Application) {
    let result: laravel::Result<()> = db::transaction(async |_| {
        create_probe().await?;
        Err(laravel::Error::msg("roll back"))
    })
    .await;

    assert!(result.is_err());
    app.assert_database_missing("users", json!({ "email": MARKER })).await;
    app.assert_database_missing("users", json!({ "email": "probe@example.test" }))
        .await;
}
