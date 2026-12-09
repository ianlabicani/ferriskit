use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::errors::AccessControlError;
use crate::models::User;

#[model(hooks)]
pub struct Role {
    pub id: u64,
    pub name: String,
    #[default]
    pub is_protected: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

#[model(hooks)]
pub struct Permission {
    pub id: u64,
    pub name: String,
    #[default]
    pub is_protected: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl Hooks for Role {
    async fn creating(role: &mut Draft<Self>) -> laravel::Result<()> {
        Ok(ensure_protection_is_bootstrapped(role.get(Role::is_protected))?)
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        ensure_protection_is_unchanged(changes.has(Role::is_protected))?;
        if self.is_protected && changes.has(Role::name) {
            return Err(AccessControlError::ProtectedRoleCannotBeRenamed.into());
        }
        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_protected {
            return Err(AccessControlError::ProtectedRoleCannotBeDeleted.into());
        }
        if User::query()
            .has_where(User::roles, Role::id.eq(self.id))
            .exists()
            .await?
        {
            return Err(AccessControlError::RoleIsInUse.into());
        }
        Ok(())
    }
}

impl Hooks for Permission {
    async fn creating(permission: &mut Draft<Self>) -> laravel::Result<()> {
        Ok(ensure_protection_is_bootstrapped(
            permission.get(Permission::is_protected),
        )?)
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        ensure_protection_is_unchanged(changes.has(Permission::is_protected))?;
        if self.is_protected && changes.has(Permission::name) {
            return Err(AccessControlError::ProtectedPermissionCannotBeRenamed.into());
        }
        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_protected {
            return Err(AccessControlError::ProtectedPermissionCannotBeDeleted.into());
        }
        if Role::query()
            .has_where(Role::permissions, Permission::id.eq(self.id))
            .exists()
            .await?
        {
            return Err(AccessControlError::PermissionIsInUse.into());
        }
        Ok(())
    }
}

/// The `creating` rule every protectable model shares: only the bootstrap sets the marker.
pub fn ensure_protection_is_bootstrapped(is_protected: Option<&bool>) -> Result<(), AccessControlError> {
    if is_protected == Some(&true) && BOOTSTRAPPING.try_with(|()| ()).is_err() {
        return Err(AccessControlError::ProtectionMarkerCannotBeChanged);
    }
    Ok(())
}

/// The `updating` rule every protectable model shares: the marker never changes after creation.
pub fn ensure_protection_is_unchanged(changed: bool) -> Result<(), AccessControlError> {
    if changed {
        return Err(AccessControlError::ProtectionMarkerCannotBeChanged);
    }
    Ok(())
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: fake.unique().slug()
        })
    }
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        create!(Permission {
            name: format!("manage {}", fake.unique().slug())
        })
    }
}

tokio::task_local! {
    static BOOTSTRAPPING: ();
}

/// Runs `writes` as the bootstrap, the only code allowed to create protected records.
pub(super) async fn bootstrapping<T>(writes: impl Future<Output = T>) -> T {
    BOOTSTRAPPING.scope((), writes).await
}
