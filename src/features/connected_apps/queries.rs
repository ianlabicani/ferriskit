use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::models::{AppClient, AppGrant, Credential};
use crate::features::access_control::Actor;
use crate::models::User;

/// A registered app, or `None` when it is unknown or never registered `redirect_uri`.
pub struct AppClientQuery;

impl AppClientQuery {
    pub async fn handle(&self, client: Uuid, redirect_uri: &str) -> laravel::Result<Option<AppClient>> {
        Ok(AppClient::find(client)
            .await?
            .filter(|client| client.may_redirect_to(redirect_uri)))
    }
}

/// An app the user approved, however many times.
pub struct ConnectedApp {
    pub client: AppClient,
    pub approved_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
}

/// The apps that can act for the actor now, most recently approved first. A user connects few, so the
/// list has no pages.
pub struct ConnectedAppListQuery;

impl ConnectedAppListQuery {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Vec<ConnectedApp>> {
        let grants = AppGrant::query()
            .filter(AppGrant::user_id.eq(actor.user().id))
            .filter(AppGrant::refresh_id.is_not_null())
            .filter(AppGrant::expires_at.gt(laravel::now()))
            .with(AppGrant::app_client)
            .latest(AppGrant::created_at)
            .order_by(AppGrant::id.desc())
            .get()
            .await?;
        let mut apps: Vec<ConnectedApp> = Vec::new();
        for grant in grants {
            match apps.iter_mut().find(|app| app.client.id == grant.app_client_id) {
                Some(app) => app.last_used_at = app.last_used_at.max(grant.last_used_at),
                None => apps.push(ConnectedApp {
                    client: (*grant.app_client).clone(),
                    approved_at: grant.created_at,
                    last_used_at: grant.last_used_at,
                }),
            }
        }
        Ok(apps)
    }
}

/// The approval behind an app's access token, with the user who gave it; `None` for a token that is
/// made up, expired, or disconnected.
pub struct AppGrantByAccessTokenQuery;

impl AppGrantByAccessTokenQuery {
    pub async fn handle(&self, bearer: &str) -> laravel::Result<Option<(AppGrant, User)>> {
        let Some(Credential::Access { grant, expires_at }) = Credential::open(bearer) else {
            return Ok(None);
        };
        if expires_at <= laravel::now().timestamp() {
            return Ok(None);
        }
        let Some(grant) = AppGrant::find(grant).await? else {
            return Ok(None);
        };
        let user = User::find_or_fail(grant.user_id).await?;
        Ok(Some((grant, user)))
    }
}
