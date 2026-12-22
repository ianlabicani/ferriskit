use laravel::crypt;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::{self, Uuid};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use super::redirect_uri::RedirectUri;
use crate::models::User;

/// How long an access token works before the app must refresh it.
pub const ACCESS_TOKEN_MINUTES: i64 = 60;

/// An app that registered itself to ask users for access. Anyone may register one, so its name is
/// only what it calls itself.
#[model]
pub struct AppClient {
    pub id: Uuid,
    pub name: String,
    pub redirect_uris: Json<Vec<String>>,
    /// When a user first approved it; `None` for one nobody has.
    pub approved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl AppClient {
    /// Whether the app said, when it registered, that it may be answered at `uri`, and that address is
    /// still trusted.
    pub fn may_redirect_to(&self, uri: &str) -> bool {
        let Some(asked) = RedirectUri::parse(uri).filter(RedirectUri::is_trusted) else {
            return false;
        };
        self.redirect_uris
            .iter()
            .filter_map(|registered| RedirectUri::parse(registered))
            .any(|registered| registered.matches(&asked))
    }
}

/// One approval of an app by a user, until `expires_at`, which each refresh moves on. It holds no
/// secret: see [`AppGrant::code`].
#[model]
pub struct AppGrant {
    pub id: Uuid,
    pub user_id: Uuid,
    pub app_client_id: Uuid,
    pub redirect_uri: String,
    pub code_challenge: String,
    /// The one refresh token that works now; `None` until the app exchanges its code.
    pub refresh_id: Option<Uuid>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub app_client: BelongsTo<AppClient>,
}

/// What an app's code or token decrypts to. A type of its own, so nothing else the app encrypts reads
/// as one, and one kind never passes for another.
#[derive(Serialize, Deserialize)]
struct Sealed {
    app_grant: Credential,
}

#[derive(Serialize, Deserialize)]
pub(super) enum Credential {
    Code { grant: Uuid },
    Access { grant: Uuid, expires_at: Timestamp },
    Refresh { grant: Uuid, refresh: Uuid },
}

impl Credential {
    fn seal(self) -> laravel::Result<String> {
        crypt::encrypt(Sealed { app_grant: self })
    }

    /// The credential inside `sealed`, or `None` when this app did not make it.
    pub(super) fn open(sealed: &str) -> Option<Self> {
        crypt::decrypt::<Sealed>(sealed).ok().map(|sealed| sealed.app_grant)
    }
}

impl AppGrant {
    /// The authorization code to send the app: this row's id, encrypted and signed with `APP_KEY`.
    pub fn code(&self) -> laravel::Result<String> {
        Credential::Code { grant: self.id }.seal()
    }

    /// A new access token.
    pub fn access_token(&self) -> laravel::Result<String> {
        Credential::Access {
            grant: self.id,
            expires_at: laravel::now().timestamp() + ACCESS_TOKEN_MINUTES.minutes(),
        }
        .seal()
    }

    /// The refresh token that works now, or `None` before the code was exchanged.
    pub fn refresh_token(&self) -> laravel::Result<Option<String>> {
        let seal = |refresh| {
            Credential::Refresh {
                grant: self.id,
                refresh,
            }
            .seal()
        };
        self.refresh_id.map(seal).transpose()
    }
}

#[factory(AppClient)]
pub struct AppClientFactory;

impl AppClientFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AppClient> {
        create!(AppClient {
            name: fake.word(),
            redirect_uris: vec!["https://claude.ai/callback".to_string()],
        })
    }
}

#[factory(AppGrant)]
pub struct AppGrantFactory;

impl AppGrantFactory {
    /// An app that is connected: its code was exchanged.
    fn definition(_: &mut Faker) -> impl IntoCreate<AppGrant> {
        create!(AppGrant {
            user: User::factory(),
            app_client: AppClient::factory(),
            redirect_uri: "https://claude.ai/callback",
            code_challenge: "used",
            refresh_id: Some(str::uuid()),
            expires_at: laravel::now() + 30.days(),
        })
    }

    pub fn expired(self) -> Self {
        self.state(|grant, _| grant.expires_at(laravel::now() - 1.minutes()))
    }
}
