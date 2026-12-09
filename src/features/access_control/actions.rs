use laravel::db;
use laravel::model::create;

use super::errors::AccessControlError;
use super::models::{Permission, Role, bootstrapping};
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
