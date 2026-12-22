use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

/// A device or password manager a user signs in with. It holds a public key, so a copy of the row
/// signs nobody in.
#[model]
pub struct Passkey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    /// The authenticator's own id for it, in hexadecimal.
    pub credential_id: String,
    /// `webauthn_rs`'s record of it: the public key, the use counter, and what the device can do.
    pub credential: Json<Value>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[factory(Passkey)]
pub struct PasskeyFactory;

impl PasskeyFactory {
    /// A row to list or delete. It cannot sign in; `tests/passkeys/support.rs` has one that can.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Passkey> {
        create!(Passkey {
            user: User::factory(),
            name: fake.word(),
            credential_id: hex(laravel::str::uuid().as_bytes()),
            credential: Value::Null,
        })
    }
}
