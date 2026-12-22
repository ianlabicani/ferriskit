use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::features::access_control::{
    AccessControlError, Role, ensure_protection_is_bootstrapped, ensure_protection_is_unchanged,
    ensure_super_admin_remains_without,
};

#[model(hooks)]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_protected: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl User {
    /// This user's row, locked until the transaction ends; `None` when the password has changed since
    /// `self` was loaded. Whatever grants lasting access starts here, so that a password reset either
    /// waits and ends that access, or comes first and refuses it.
    pub async fn lock_unless_password_changed(&self) -> laravel::Result<Option<Self>> {
        let user = Self::query().lock_for_update().find(self.id).await?;
        Ok(user.filter(|user| user.password == self.password))
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// AccessControl's rules about accounts. See `.ai/rules/features/access-control.md`.
impl Hooks for User {
    async fn creating(user: &mut Draft<Self>) -> laravel::Result<()> {
        Ok(ensure_protection_is_bootstrapped(user.get(User::is_protected))?)
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        Ok(ensure_protection_is_unchanged(changes.has(User::is_protected))?)
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_protected {
            return Err(AccessControlError::ProtectedAccountCannotBeDeleted.into());
        }
        ensure_super_admin_remains_without(self.id).await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
