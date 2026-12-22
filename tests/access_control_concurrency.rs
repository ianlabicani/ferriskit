//! The last-super-admin rule under concurrent writes (Postgres). Two transactions each remove a
//! different one of the last two super admins; the second must wait for the first, then be refused.
//! `#[laravel::test]` runs everything in one uncommitted transaction, so this test uses its own
//! database and real commits.

use std::sync::Arc;
use std::time::Duration;

use app::features::access_control::{
    AccessControlError, Actor, BootstrapAccessControlAction, Permission, Role, SUPER_ADMIN, SyncUserRolesAction,
    SystemPermission,
};
use app::models::User;
use laravel::Application;
use laravel::config::database::Source;
use laravel::db;
use laravel::str::Uuid;
use laravel::task;
use laravel::testing::prelude::*;
use tokio::sync::Notify;

const DATABASE: &str = "ferriskit_concurrency";

#[derive(Clone, Copy, Debug)]
enum Removal {
    LoseRole,
    Delete,
}

impl Removal {
    async fn apply(self, actor: &Actor, user: &User) -> laravel::Result<()> {
        match self {
            Self::LoseRole => SyncUserRolesAction.handle(actor, user, &[]).await,
            Self::Delete => user.clone().delete().await,
        }
    }
}

/// The testing app on `database` instead of the configured one.
fn app_on(database: Option<&'static str>) -> Application {
    app::testing::environment()
        .with_config(move |config, _| {
            let Some(database) = database else { return };
            let default = config.database.default.clone();
            let connection = config
                .database
                .connections
                .get_mut(&default)
                .expect("a default connection");
            if let Source::Url(url) = &mut connection.source {
                let (base, query) = url.split_once('?').map_or((url.as_str(), None), |(b, q)| (b, Some(q)));
                let server = base.rsplit_once('/').map_or(base, |(server, _)| server);
                *url = format!(
                    "{server}/{database}{}",
                    query.map(|q| format!("?{q}")).unwrap_or_default()
                );
            }
        })
        .create()
}

async fn super_admin_holders() -> laravel::Result<Vec<Uuid>> {
    let role = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let mut ids: Vec<Uuid> = role.users().get().await?.iter().map(|user| user.id).collect();
    ids.sort();
    Ok(ids)
}

#[tokio::test]
async fn the_last_super_admin_survives_concurrent_removals() -> laravel::Result<()> {
    app_on(None)
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_concurrency").statement().await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on(Some(DATABASE));
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let root = BootstrapAccessControlAction
            .handle("Root", "root@example.com", "password")
            .await?;
        let assign_permissions = Permission::query()
            .filter(Permission::name.eq(SystemPermission::AssignPermissions.name()))
            .first_or_fail()
            .await?;
        let assigner = Role::factory().create().await?;
        assigner.permissions().attach([&assign_permissions]).await?;
        let operator = User::factory().create().await?;
        operator.roles().attach([&assigner]).await?;
        // Acts throughout, without being a super admin itself.
        let actor = Actor::trusted(operator);
        let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
        let mut survivor = root;

        for holder_removal in [Removal::LoseRole, Removal::Delete] {
            for contender_removal in [Removal::LoseRole, Removal::Delete] {
                let case = format!("holder {holder_removal:?}, contender {contender_removal:?}");
                let holder = User::factory().create().await?;
                let contender = User::factory().create().await?;
                SyncUserRolesAction.handle(&actor, &holder, &[super_admin.id]).await?;
                SyncUserRolesAction
                    .handle(&actor, &contender, &[super_admin.id])
                    .await?;
                SyncUserRolesAction.handle(&actor, &survivor, &[]).await?;
                assert_eq!(super_admin_holders().await?, [holder.id, contender.id], "{case}: setup");

                let (locked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
                let holding = task::spawn({
                    let (actor, holder, locked, release) =
                        (actor.clone(), holder.clone(), locked.clone(), release.clone());
                    async move {
                        db::transaction(async |_| {
                            holder_removal.apply(&actor, &holder).await?;
                            locked.notify_one();
                            release.notified().await;
                            Ok(())
                        })
                        .await
                    }
                });
                let mut holding = holding;
                tokio::select! {
                    () = locked.notified() => {}
                    finished = &mut holding => panic!("{case}: the holder finished before locking: {finished:?}"),
                }
                let contending = task::spawn({
                    let (actor, contender) = (actor.clone(), contender.clone());
                    async move { db::transaction(async |_| contender_removal.apply(&actor, &contender).await).await }
                });

                tokio::time::sleep(Duration::from_millis(300)).await;
                assert!(
                    !contending.is_finished(),
                    "{case}: the contender should wait for the holder's lock"
                );
                release.notify_one();
                holding.await??;
                let refused = contending.await?.expect_err("the contender should be refused");

                assert_eq!(
                    refused.downcast_ref::<AccessControlError>(),
                    Some(&AccessControlError::LastSuperAdminCannotBeRemoved),
                    "{case}: {refused:?}"
                );
                assert_eq!(
                    super_admin_holders().await?,
                    [contender.id],
                    "{case}: one super admin remains"
                );
                survivor = contender;
            }
        }
        Ok::<(), laravel::Error>(())
    })
    .await
}
