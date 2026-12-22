use std::collections::BTreeSet;

use laravel::auth::Authorizable;
use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;

use super::actor::Actor;
use super::errors::AccessControlError;
use super::models::{Permission, Role, bootstrapping, ensure_super_admin_remains_without, lock_grants};
use super::policies::RolePolicy;
use super::system::{SUPER_ADMIN, SystemPermission};
use crate::models::User;

/// Creates the protected system permissions, the protected super-admin role holding them, and a
/// protected super-admin user, reusing whatever already exists. The only way to create a protected
/// record.
pub struct BootstrapAccessControlAction;

impl BootstrapAccessControlAction {
    pub async fn handle(&self, name: &str, email: &str, password: &str) -> laravel::Result<User> {
        db::transaction(async |_| {
            bootstrapping(async {
                let mut permissions = Vec::new();
                for permission in SystemPermission::ALL {
                    permissions.push(protected_permission(permission.name()).await?);
                }
                let role = protected_role(SUPER_ADMIN).await?;
                role.permissions().sync(&permissions).await?;

                let user = match User::query().filter(User::email.eq(email)).first().await? {
                    Some(user) if user.is_protected => user,
                    Some(_) => return Err(AccessControlError::SystemRecordIsNotProtected(email.to_string()).into()),
                    None => {
                        create!(User {
                            name,
                            email,
                            password,
                            email_verified_at: laravel::now(),
                            is_protected: true
                        })
                        .await?
                    }
                };
                user.roles().sync([role.id]).await?;
                Ok(user)
            })
            .await
        })
        .await
    }
}

async fn protected_permission(name: &str) -> laravel::Result<Permission> {
    match Permission::query().filter(Permission::name.eq(name)).first().await? {
        Some(permission) if permission.is_protected => Ok(permission),
        Some(_) => Err(AccessControlError::SystemRecordIsNotProtected(name.to_string()).into()),
        None => Ok(create!(Permission {
            name,
            is_protected: true
        })
        .await?),
    }
}

async fn protected_role(name: &str) -> laravel::Result<Role> {
    match Role::query().filter(Role::name.eq(name)).first().await? {
        Some(role) if role.is_protected => Ok(role),
        Some(_) => Err(AccessControlError::SystemRecordIsNotProtected(name.to_string()).into()),
        None => Ok(create!(Role {
            name,
            is_protected: true
        })
        .await?),
    }
}

pub struct CreateRoleAction;

impl CreateRoleAction {
    pub async fn handle(&self, name: &str) -> laravel::Result<Role> {
        let role = create!(Role { name }).await?;
        tracing::info!(role.id = %role.id, role.name = name, "Role created");
        Ok(role)
    }
}

pub struct UpdateRoleAction;

impl UpdateRoleAction {
    pub async fn handle(&self, mut role: Role, name: &str) -> laravel::Result<Role> {
        update!(role { name }).await?;
        tracing::info!(role.id = %role.id, role.name = name, "Role renamed");
        Ok(role)
    }
}

pub struct DeleteRoleAction;

impl DeleteRoleAction {
    pub async fn handle(&self, role: Role) -> laravel::Result<()> {
        let (id, name) = (role.id, role.name.clone());
        db::transaction(async |_| {
            lock_grants().await?;
            role.delete().await
        })
        .await?;
        tracing::info!(role.id = %id, role.name = name, "Role deleted");
        Ok(())
    }
}

pub struct CreatePermissionAction;

impl CreatePermissionAction {
    pub async fn handle(&self, name: &str) -> laravel::Result<Permission> {
        let permission = create!(Permission { name }).await?;
        tracing::info!(permission.id = %permission.id, permission.name = name, "Permission created");
        Ok(permission)
    }
}

pub struct UpdatePermissionAction;

impl UpdatePermissionAction {
    pub async fn handle(&self, mut permission: Permission, name: &str) -> laravel::Result<Permission> {
        db::transaction(async |_| {
            lock_grants().await?;
            update!(permission { name }).await
        })
        .await?;
        tracing::info!(permission.id = %permission.id, permission.name = name, "Permission renamed");
        Ok(permission)
    }
}

pub struct DeletePermissionAction;

impl DeletePermissionAction {
    pub async fn handle(&self, permission: Permission) -> laravel::Result<()> {
        let (id, name) = (permission.id, permission.name.clone());
        db::transaction(async |_| {
            lock_grants().await?;
            permission.delete().await
        })
        .await?;
        tracing::info!(permission.id = %id, permission.name = name, "Permission deleted");
        Ok(())
    }
}

/// Grants `role` exactly `permissions`. A 403 when the actor may not assign permissions, asked again here
/// because they may have lost that since the handler asked.
pub struct SyncRolePermissionsAction;

impl SyncRolePermissionsAction {
    pub async fn handle(&self, actor: &Actor, role: &Role, permissions: &[Uuid]) -> laravel::Result<()> {
        db::transaction(async |_| {
            lock_grants().await?;
            actor.user().authorize(RolePolicy::assign_permissions, ()).await?;
            let mut granted = permissions.to_vec();
            if role.is_protected {
                // A protected role keeps every protected permission, whatever the caller sends.
                let protected = Permission::query()
                    .filter(Permission::is_protected.eq(true))
                    .get()
                    .await?;
                granted.extend(protected.iter().map(|permission| permission.id));
            }
            role.permissions().sync(granted).await?;
            Ok::<_, laravel::Error>(())
        })
        .await?;
        tracing::info!(role.id = %role.id, permissions = ?permissions, "Role permissions synced");
        Ok(())
    }
}

/// Gives `user` exactly the roles `roles`, as `actor`.
pub struct SyncUserRolesAction;

impl SyncUserRolesAction {
    pub async fn handle(&self, actor: &Actor, user: &User, roles: &[Uuid]) -> laravel::Result<()> {
        db::transaction(async |_| {
            // Before anything is read, so an actor losing a role right now cannot still hand it on.
            lock_grants().await?;
            actor.user().authorize(RolePolicy::assign_to_users, ()).await?;
            let current: BTreeSet<Uuid> = user.roles().get().await?.iter().map(|role| role.id).collect();
            let requested: BTreeSet<Uuid> = roles.iter().copied().collect();
            let changed: Vec<Uuid> = current.symmetric_difference(&requested).copied().collect();

            ensure_actor_holds_every_permission_of(actor, &changed).await?;
            let removing =
                Role::query().filter(Role::id.is_in(current.difference(&requested).copied().collect::<Vec<_>>()));
            if removing.filter(Role::name.eq(SUPER_ADMIN)).exists().await? {
                ensure_super_admin_remains_without(user.id).await?;
            }

            user.roles().sync(roles.to_vec()).await?;
            Ok::<_, laravel::Error>(())
        })
        .await?;
        tracing::info!(actor.id = %actor.user().id, user.id = %user.id, roles = ?roles, "User roles synced");
        Ok(())
    }
}

/// An actor adds or removes only roles whose every permission they hold, unless they may assign
/// permissions.
async fn ensure_actor_holds_every_permission_of(actor: &Actor, roles: &[Uuid]) -> laravel::Result<()> {
    if roles.is_empty() || actor.has_permission(SystemPermission::AssignPermissions).await? {
        return Ok(());
    }
    let held: Vec<Uuid> = actor
        .permissions()
        .await?
        .iter()
        .map(|permission| permission.id)
        .collect();
    let beyond = Permission::query()
        .has_where(Permission::roles, Role::id.is_in(roles.to_vec()))
        .filter(Permission::id.is_not_in(held))
        .exists()
        .await?;
    if beyond {
        return Err(AccessControlError::RoleExceedsActorPermissions.into());
    }
    Ok(())
}
