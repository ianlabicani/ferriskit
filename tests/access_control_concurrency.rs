//! The last-super-admin rule under concurrent writes (Postgres). Two transactions each remove a
//! different one of the last two super admins; the second must wait for the first, then be refused.
//! `#[laravel::test]` runs everything in one uncommitted transaction, so this test uses its own
//! database and real commits.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use app::features::access_control::{
    AccessControlError, Actor, BootstrapAccessControlAction, DeletePermissionAction, DeleteRoleAction, Permission,
    Role, SUPER_ADMIN, SyncRolePermissionsAction, SyncUserRolesAction, SystemPermission, UpdatePermissionAction,
};
use app::models::User;
use app::testing::on_database;
use laravel::Application;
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

/// The testing app on `database`.
fn app_on(database: &'static str) -> Application {
    on_database(app::testing::environment(), database).create()
}

async fn super_admin_holders() -> laravel::Result<BTreeSet<Uuid>> {
    let role = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;

    Ok(role.users().get().await?.iter().map(|user| user.id).collect())
}

#[tokio::test]
async fn the_last_super_admin_survives_concurrent_removals() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_concurrency").statement().await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on(DATABASE);
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let root = BootstrapAccessControlAction
            .handle("Root", "root@example.com", "password")
            .await?;
        let assigning = Permission::query()
            .filter(Permission::name.is_in([
                SystemPermission::AssignPermissions.name(),
                SystemPermission::AssignRoles.name(),
            ]))
            .get()
            .await?;
        let assigner = Role::factory().create().await?;
        assigner.permissions().attach(&assigning).await?;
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
                assert_eq!(
                    super_admin_holders().await?,
                    BTreeSet::from([holder.id, contender.id]),
                    "{case}: setup"
                );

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
                    BTreeSet::from([contender.id]),
                    "{case}: one super admin remains"
                );
                survivor = contender;
            }
        }
        Ok::<(), laravel::Error>(())
    })
    .await
}

/// Someone losing a role must not hand it on, to a second account of theirs, in the same moment.
#[tokio::test]
async fn an_actor_being_demoted_grants_nothing() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_demotion_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_demotion_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_demotion_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let root = BootstrapAccessControlAction
            .handle("Root", "root@example.com", "password")
            .await?;
        let editor = Role::factory().create().await?;
        editor
            .permissions()
            .attach([&Permission::factory().create().await?])
            .await?;
        let assigner = Role::factory().create().await?;
        let assign_roles = Permission::query()
            .filter(Permission::name.eq(SystemPermission::AssignRoles.name()))
            .first_or_fail()
            .await?;
        assigner.permissions().attach([&assign_roles]).await?;
        let demoted = User::factory().create().await?;
        demoted.roles().attach([&editor, &assigner]).await?;
        let second = User::factory().create().await?;

        let (removed, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let demoting = task::spawn({
            let (demoted, removed, release) = (demoted.clone(), removed.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    SyncUserRolesAction
                        .handle(&Actor::trusted(root), &demoted, &[assigner.id])
                        .await?;
                    removed.notify_one();
                    release.notified().await;
                    Ok::<_, laravel::Error>(())
                })
                .await
            }
        });
        removed.notified().await;
        let granting = task::spawn({
            let second = second.clone();
            async move {
                SyncUserRolesAction
                    .handle(&Actor::trusted(demoted), &second, &[editor.id])
                    .await
            }
        });
        tokio::time::sleep(Duration::from_millis(300)).await;
        release.notify_one();
        demoting.await??;

        let refused = granting.await?.expect_err("the demoted actor should be refused");
        assert_eq!(
            refused.downcast_ref::<AccessControlError>(),
            Some(&AccessControlError::RoleExceedsActorPermissions)
        );
        assert!(second.roles().get().await?.is_empty());
        Ok::<(), laravel::Error>(())
    })
    .await
}

/// The same moment, through the page that decides what a role grants.
#[tokio::test]
async fn an_actor_being_demoted_adds_no_permission_to_a_role_they_keep() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_role_grant_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_role_grant_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_role_grant_concurrency");
    app.command("migrate").await.assert_successful();
    let requests = Arc::new(app_on("ferriskit_role_grant_concurrency"));
    app.scope(async || {
        let root = BootstrapAccessControlAction
            .handle("Root", "root@example.com", "password")
            .await?;
        let kept = Role::factory().create().await?;
        let demoted = User::factory().create().await?;
        let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
        demoted.roles().attach([&super_admin, &kept]).await?;
        let assign = Permission::query()
            .filter(Permission::name.eq(SystemPermission::AssignPermissions.name()))
            .first_or_fail()
            .await?;

        let (removed, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let demoting = task::spawn({
            let (demoted, removed, release) = (demoted.clone(), removed.clone(), release.clone());
            async move {
                db::transaction(async |_| {
                    SyncUserRolesAction
                        .handle(&Actor::trusted(root), &demoted, &[kept.id])
                        .await?;
                    removed.notify_one();
                    release.notified().await;
                    Ok::<_, laravel::Error>(())
                })
                .await
            }
        });
        removed.notified().await;
        let page = format!("/settings/roles/{}/permissions", kept.id);
        let granting = requests
            .put(&page)
            .from(&page)
            .acting_as(&demoted)
            .form([("permissions[]", assign.id.to_string())]);
        let (answer, ()) = tokio::join!(async { granting.await }, async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            release.notify_one();
        });
        demoting.await??;

        answer.assert_forbidden();
        assert!(kept.permissions().get().await?.is_empty());
        Ok::<(), laravel::Error>(())
    })
    .await
}

#[derive(Clone, Copy, Debug)]
enum Contender {
    DeleteRole,
    DeletePermission,
    RenamePermission,
}

/// A role or permission being handed out must not be deleted, or a permission renamed, in the same moment.
#[tokio::test]
async fn what_is_being_granted_is_neither_deleted_nor_renamed() -> laravel::Result<()> {
    app_on("postgres")
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_grant_concurrency WITH (FORCE)")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_grant_concurrency")
                .statement()
                .await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

    let app = app_on("ferriskit_grant_concurrency");
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let root = BootstrapAccessControlAction
            .handle("Root", "root@example.com", "password")
            .await?;
        for (contender, refusal) in [
            (Contender::DeleteRole, AccessControlError::RoleIsInUse),
            (Contender::DeletePermission, AccessControlError::PermissionIsInUse),
            (
                Contender::RenamePermission,
                AccessControlError::GrantedPermissionCannotBeRenamed,
            ),
        ] {
            let role = Role::factory().create().await?;
            let permission = Permission::factory().create().await?;
            let user = User::factory().create().await?;

            let (granted, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
            let granting = task::spawn({
                let (actor, role, permission) = (Actor::trusted(root.clone()), role.clone(), permission.id);
                let (user, granted, release) = (user.clone(), granted.clone(), release.clone());
                async move {
                    db::transaction(async |_| {
                        SyncRolePermissionsAction.handle(&actor, &role, &[permission]).await?;
                        SyncUserRolesAction.handle(&actor, &user, &[role.id]).await?;
                        granted.notify_one();
                        release.notified().await;
                        Ok::<_, laravel::Error>(())
                    })
                    .await
                }
            });
            granted.notified().await;
            let contending = task::spawn({
                let (role, permission) = (role.clone(), permission.clone());
                async move {
                    match contender {
                        Contender::DeleteRole => DeleteRoleAction.handle(role).await,
                        Contender::DeletePermission => DeletePermissionAction.handle(permission).await,
                        Contender::RenamePermission => UpdatePermissionAction
                            .handle(permission, "something else")
                            .await
                            .map(drop),
                    }
                }
            });
            tokio::time::sleep(Duration::from_millis(300)).await;
            release.notify_one();
            granting.await??;

            let refused = contending.await?.expect_err("the grant came first");
            assert_eq!(
                refused.downcast_ref::<AccessControlError>(),
                Some(&refusal),
                "{contender:?}"
            );
            assert_eq!(user.roles().get().await?.len(), 1, "{contender:?}");
            assert_eq!(role.permissions().get().await?.len(), 1, "{contender:?}");
        }
        Ok::<(), laravel::Error>(())
    })
    .await
}
