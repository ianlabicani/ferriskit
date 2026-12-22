use laravel::OrAbort;
use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Uuid};
use laravel::stream::TryStreamExt;
use laravel::time::{Timestamp, ToSpan};

use super::models::{AppClient, AppGrant, Credential};
use crate::features::access_control::Actor;
use crate::mail::{SecurityChange, tell};
use crate::models::User;

/// How long an app has to exchange its code.
const CODE_MINUTES: i64 = 5;

/// How long an app stays connected without refreshing.
const IDLE_DAYS: i64 = 30;

/// How long an app that nobody approved stays registered.
const UNAPPROVED_DAYS: i64 = 7;

/// Registers an app that wants to ask users for access. It gains nothing until a user approves it.
/// The handler refuses a bad `redirect_uris` entry; one that slipped by would never match.
pub struct RegisterAppClientAction;

impl RegisterAppClientAction {
    pub async fn handle(&self, name: &str, redirect_uris: &[String]) -> laravel::Result<AppClient> {
        create!(AppClient {
            name,
            redirect_uris: redirect_uris.to_vec()
        })
        .await
    }
}

/// Forgets apps that registered and were never approved, because anyone may register any number. One
/// that was approved stays, even disconnected: it remembers its id and would fail to connect again.
pub struct DeleteUnapprovedAppClientsAction;

impl DeleteUnapprovedAppClientsAction {
    pub async fn handle(&self) -> laravel::Result<()> {
        let mut pages = AppClient::query()
            .filter(AppClient::approved_at.is_null())
            .filter(AppClient::created_at.lt(laravel::now() - UNAPPROVED_DAYS.days()))
            // Approved before `approved_at` was kept.
            .filter(db::raw!(
                "NOT EXISTS (SELECT 1 FROM app_grants WHERE app_grants.app_client_id = app_clients.id)"
            ))
            .chunk_by_id(100);
        let mut deleted = 0;
        while let Some(clients) = pages.try_next().await? {
            for client in clients {
                deleted += usize::from(forget_unless_approved(client.id).await?);
            }
        }
        tracing::info!(deleted, "Unapproved apps forgotten");
        Ok(())
    }
}

/// Reads the app again under a lock, since a user may have approved it a moment ago.
async fn forget_unless_approved(client: Uuid) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let client = AppClient::query().lock_for_update().find(client).await?;
        let Some(client) = client.filter(|client| client.approved_at.is_none()) else {
            return Ok(false);
        };
        client.delete().await?;
        Ok(true)
    })
    .await
}

/// The most approvals one user holds, so that ending them all stays quick.
const MOST_GRANTS: usize = 50;

/// Records that the actor approved an app, and forgets their approvals that ran out, and the oldest
/// beyond [`MOST_GRANTS`]. `None` when the app is unknown or never registered `redirect_uri`; a 401 when
/// the actor's password has changed since they were loaded.
pub struct ApproveAppAction;

impl ApproveAppAction {
    pub async fn handle(
        &self,
        actor: &Actor,
        client: Uuid,
        redirect_uri: &str,
        code_challenge: &str,
    ) -> laravel::Result<Option<AppGrant>> {
        let user = actor.user();
        let grant = db::transaction(async |_| {
            user.lock_unless_password_changed().await?.or_abort(401)?;
            // Locked, so the daily clean-up does not forget the app meanwhile.
            let client = AppClient::query().lock_for_update().find(client).await?;
            let Some(mut client) = client.filter(|client| client.may_redirect_to(redirect_uri)) else {
                return Ok(None);
            };
            let now = Timestamp::from(laravel::now());
            let grants = AppGrant::query()
                .filter(AppGrant::user_id.eq(user.id))
                .latest(AppGrant::created_at)
                .order_by(AppGrant::id.desc())
                .get()
                .await?;
            let (working, ended): (Vec<_>, Vec<_>) = grants.into_iter().partition(|grant| grant.expires_at > now);
            for grant in ended.into_iter().chain(working.into_iter().skip(MOST_GRANTS - 1)) {
                grant.delete().await?;
            }
            if client.approved_at.is_none() {
                update!(client {
                    approved_at: laravel::now()
                })
                .await?;
            }
            let name = client.name.clone();
            tell(user, SecurityChange::AppConnected { name }).await?;
            let grant = create!(AppGrant {
                user_id: user.id,
                app_client_id: client.id,
                redirect_uri,
                code_challenge,
                expires_at: laravel::now() + CODE_MINUTES.minutes(),
            })
            .await?;
            Ok::<_, laravel::Error>(Some(grant))
        })
        .await?;
        if let Some(grant) = &grant {
            tracing::info!(user.id = %user.id, app_client.id = %grant.app_client_id, "App approved");
        }
        Ok(grant)
    }
}

/// What an app offers for tokens.
pub enum AppCredential<'a> {
    /// The code it was sent, the address it was sent to, and the secret behind its challenge (PKCE).
    Code {
        code: &'a str,
        redirect_uri: &'a str,
        verifier: &'a str,
    },
    Refresh(&'a str),
}

/// Trades an app's code or refresh token for new tokens, read from the returned grant; `None` when it
/// is refused. Each works once. Offering a used one again means someone copied it, so that
/// disconnects the app.
pub struct IssueAppTokensAction;

impl IssueAppTokensAction {
    pub async fn handle(&self, client: Uuid, credential: AppCredential<'_>) -> laravel::Result<Option<AppGrant>> {
        let sealed = match &credential {
            AppCredential::Code { code, .. } => Credential::open(code),
            AppCredential::Refresh(token) => Credential::open(token),
        };
        let Some(sealed) = sealed else { return Ok(None) };
        db::transaction(async |_| {
            let (id, offered) = match sealed {
                Credential::Code { grant } => (grant, None),
                Credential::Refresh { grant, refresh } => (grant, Some(refresh)),
                Credential::Access { .. } => return Ok(None),
            };
            // Locked, so of two requests with one credential the second sees that it was used.
            let grant = AppGrant::query()
                .filter(AppGrant::id.eq(id))
                .filter(AppGrant::app_client_id.eq(client))
                .filter(AppGrant::expires_at.gt(laravel::now()))
                .lock_for_update()
                .first()
                .await?;
            let Some(mut grant) = grant else { return Ok(None) };

            if grant.refresh_id != offered {
                tracing::warn!(user.id = %grant.user_id, app_client.id = %client, "App disconnected: a used credential came back");
                grant.delete().await?;
                return Ok(None);
            }
            let proven = match (&credential, offered) {
                (AppCredential::Code { redirect_uri, verifier, .. }, None) => {
                    grant.redirect_uri == *redirect_uri && answers_challenge(&grant, verifier).await?
                }
                (AppCredential::Refresh(_), Some(_)) => true,
                _ => false,
            };
            if !proven {
                return Ok(None);
            }
            update!(grant {
                refresh_id: Some(str::uuid()),
                expires_at: laravel::now() + IDLE_DAYS.days(),
            })
            .await?;
            Ok(Some(grant))
        })
        .await
    }
}

/// Whether the grant's challenge is the unpadded base64url of the verifier's SHA-256 (RFC 7636, S256).
/// Postgres computes it, because no crate this app depends on offers SHA-256.
async fn answers_challenge(grant: &AppGrant, verifier: &str) -> laravel::Result<bool> {
    if !(43..=128).contains(&verifier.len()) {
        return Ok(false);
    }
    AppGrant::query()
        .filter(AppGrant::id.eq(grant.id))
        .filter(db::raw!(
            "code_challenge = translate(rtrim(encode(sha256(convert_to({verifier}::text, 'UTF8')), 'base64'), '='), '+/', '-_')"
        ))
        .exists()
        .await
}

/// Disconnects one app from the actor's account: its tokens stop working. An app the actor never
/// connected is a 404, like a missing one.
pub struct DisconnectAppAction;

impl DisconnectAppAction {
    pub async fn handle(&self, actor: &Actor, client: Uuid) -> laravel::Result<()> {
        let user = actor.user().id;
        db::transaction(async |_| {
            let grants = AppGrant::query()
                .filter(AppGrant::user_id.eq(user))
                .filter(AppGrant::app_client_id.eq(client))
                .get()
                .await?;
            laravel::abort_if(grants.is_empty(), 404)?;
            for grant in grants {
                grant.delete().await?;
            }
            Ok(())
        })
        .await?;
        tracing::info!(user.id = %user, app_client.id = %client, "App disconnected");
        Ok(())
    }
}

/// Disconnects every app from `owner`, including one still exchanging its code.
pub struct DisconnectAllAppsAction;

impl DisconnectAllAppsAction {
    pub async fn handle(&self, owner: &User) -> laravel::Result<()> {
        db::transaction(async |_| {
            let grants = AppGrant::query().filter(AppGrant::user_id.eq(owner.id)).get().await?;
            for grant in grants {
                grant.delete().await?;
            }
            Ok(())
        })
        .await
    }
}

/// Marks an app as used now, at most once a minute, so a busy app doesn't write on every request.
pub struct RecordAppUseAction;

impl RecordAppUseAction {
    pub async fn handle(&self, grant: &mut AppGrant) -> laravel::Result<()> {
        let now = laravel::now();
        if grant
            .last_used_at
            .is_none_or(|used| used < Timestamp::from(now.clone() - 1.minutes()))
        {
            update!(grant { last_used_at: now }).await?;
        }
        Ok(())
    }
}

/// Clears away approvals that ran out, which already let no app in.
pub struct DeleteEndedAppGrantsAction;

impl DeleteEndedAppGrantsAction {
    pub async fn handle(&self) -> laravel::Result<()> {
        let mut pages = AppGrant::query()
            .filter(AppGrant::expires_at.lt(laravel::now()))
            .chunk_by_id(100);
        let mut deleted = 0;
        while let Some(grants) = pages.try_next().await? {
            for grant in grants {
                grant.delete().await?;
                deleted += 1;
            }
        }
        tracing::info!(deleted, "Ended app approvals cleared away");
        Ok(())
    }
}
