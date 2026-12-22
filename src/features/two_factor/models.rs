use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::totp::Totp;
use crate::models::User;

/// A user's authenticator app, at most one each. Until `confirmed_at`, its owner has not shown that
/// the app works, so signing in does not ask for it.
#[model]
pub struct Authenticator {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    #[serde(skip)]
    pub recovery_codes: Option<Encrypted<Vec<String>>>,
    /// The thirty seconds the last accepted code belongs to. That code and older ones are refused.
    pub last_step: Option<i64>,
    pub confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Authenticator {
    /// Whether signing in asks for a code.
    pub fn is_on(&self) -> bool {
        self.confirmed_at.is_some()
    }

    pub fn recovery_codes_left(&self) -> usize {
        self.recovery_codes.as_ref().map_or(0, |codes| codes.len())
    }

    /// The step of a code that is right and newer than the last accepted one.
    pub(super) fn accepts(&self, code: &str) -> Option<i64> {
        Totp::new(&self.secret)
            .step_of(code, laravel::now().timestamp().as_second())
            .filter(|step| self.last_step.is_none_or(|last| *step > last))
    }
}

#[factory(Authenticator)]
pub struct AuthenticatorFactory;

impl AuthenticatorFactory {
    /// Two-factor that is on.
    fn definition(_: &mut Faker) -> impl IntoCreate<Authenticator> {
        create!(Authenticator {
            user: User::factory(),
            secret: "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_string(),
            recovery_codes: vec!["first-code".to_string(), "second-code".to_string()],
            confirmed_at: laravel::now(),
        })
    }

    /// Setup that its owner has not confirmed.
    pub fn waiting(self) -> Self {
        self.state(|authenticator, _| {
            authenticator
                .confirmed_at(None::<Timestamp>)
                .recovery_codes(None::<Vec<String>>)
        })
    }
}
