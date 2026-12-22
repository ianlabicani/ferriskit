use laravel::crypt;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::User;

/// Lets a script or a device use the API as its owner until it expires or is revoked, which deletes
/// it. The row holds no secret: see [`ApiToken::plain_text`].
#[model]
pub struct ApiToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// What a bearer token decrypts to. A type of its own, so nothing else the app encrypts reads as one.
#[derive(Serialize, Deserialize)]
struct Bearer {
    api_token: Uuid,
}

impl ApiToken {
    /// The bearer token to give the owner: this row's id, encrypted and signed with `APP_KEY`. Someone
    /// who reads the database cannot make one, and changing one breaks its signature.
    pub fn plain_text(&self) -> laravel::Result<String> {
        crypt::encrypt(Bearer { api_token: self.id })
    }

    /// The id inside a bearer token, or `None` when this app did not make it.
    pub(super) fn id_in(bearer: &str) -> Option<Uuid> {
        crypt::decrypt::<Bearer>(bearer).ok().map(|bearer| bearer.api_token)
    }
}

#[factory(ApiToken)]
pub struct ApiTokenFactory;

impl ApiTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApiToken> {
        create!(ApiToken {
            user: User::factory(),
            name: fake.word(),
            expires_at: laravel::now() + 90.days(),
        })
    }

    pub fn expired(self) -> Self {
        self.state(|token, _| token.expires_at(laravel::now() - 1.minutes()))
    }
}
