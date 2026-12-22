//! One code sent twice at the same moment (Postgres). The second exchange must wait for the first, see
//! that the code was used, and disconnect the app. It needs real commits, so its own database.

use std::sync::Arc;
use std::time::Duration;

use app::features::access_control::Actor;
use app::features::connected_apps::{
    AppClient, AppCredential, AppGrant, ApproveAppAction, DeleteUnapprovedAppClientsAction, IssueAppTokensAction,
};
use app::models::User;
use app::testing::on_database;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{Application, db, task};
use tokio::sync::Notify;

const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

async fn exchange(grant: AppGrant) -> laravel::Result<Option<AppGrant>> {
    let credential = AppCredential::Code {
        code: &grant.code()?,
        redirect_uri: &grant.redirect_uri,
        verifier: VERIFIER,
    };
    IssueAppTokensAction.handle(grant.app_client_id, credential).await
}

#[tokio::test]
async fn one_code_never_gives_two_sets_of_tokens() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_app_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_app_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_app_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let grant = create!(AppGrant::factory() { code_challenge: CHALLENGE, refresh_id: None }).await?;

        let (locked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let first = task::spawn({
            let (grant, locked, release) = (grant.clone(), locked.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    let issued = exchange(grant).await?;
                    locked.notify_one();
                    release.notified().await;
                    Ok(issued)
                })
                .await
            }
        });
        locked.notified().await;
        let second = task::spawn(exchange(grant));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!second.is_finished(), "the second exchange waits for the first");
        release.notify_one();

        assert!(first.await??.is_some());
        assert!(second.await??.is_none());
        assert_eq!(AppGrant::query().count().await?, 0);
        Ok::<(), laravel::Error>(())
    })
    .await
}

/// The daily clean-up must not forget an app a user is approving at that moment.
#[tokio::test]
async fn an_app_being_approved_is_not_forgotten() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_app_cleanup_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_app_cleanup_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_app_cleanup_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let user = User::factory().create().await?;
        let client = create!(AppClient::factory() { created_at: laravel::now() - (8 * 24).hours() }).await?;

        let (approved, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let approving = task::spawn({
            let (id, uri) = (client.id, client.redirect_uris[0].clone());
            let (approved, release) = (approved.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    let grant = ApproveAppAction
                        .handle(&Actor::trusted(user), id, &uri, CHALLENGE)
                        .await?;
                    approved.notify_one();
                    release.notified().await;
                    Ok::<_, laravel::Error>(grant)
                })
                .await
            }
        });
        approved.notified().await;
        let cleaning = task::spawn(DeleteUnapprovedAppClientsAction.handle());
        tokio::time::sleep(Duration::from_millis(300)).await;
        release.notify_one();

        assert!(approving.await??.is_some());
        cleaning.await??;
        assert!(AppClient::find(client.id).await?.is_some());
        assert_eq!(AppGrant::query().count().await?, 1);
        Ok::<(), laravel::Error>(())
    })
    .await
}
