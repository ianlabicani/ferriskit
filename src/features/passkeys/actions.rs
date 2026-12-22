use laravel::OrAbort;
use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;
use webauthn_rs::prelude::{self as webauthn, DiscoverableAuthentication, PasskeyRegistration, PublicKeyCredential};
use webauthn_rs::prelude::{CredentialID, RegisterPublicKeyCredential};

use super::ceremony::{Started, begin, end, relying_party};
use super::errors::PasskeyError;
use super::models::{Passkey, hex};
use crate::features::access_control::Actor;
use crate::mail::{SecurityChange, tell};
use crate::models::User;

/// More than anyone has devices, and few enough to list and send to each.
const MAX_PER_ACCOUNT: u64 = 20;

/// Asks the actor's device for a new passkey.
pub struct StartPasskeyRegistrationAction;

impl StartPasskeyRegistrationAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Started> {
        let user = actor.user();
        let passkeys = Passkey::query().filter(Passkey::user_id.eq(user.id)).get().await?;
        if passkeys.len() as u64 >= MAX_PER_ACCOUNT {
            return Err(PasskeyError::TooMany.into());
        }
        // So a device that already has one says so, instead of making a second.
        let known = passkeys
            .iter()
            .map(|passkey| Ok(credential(passkey)?.cred_id().clone()))
            .collect::<laravel::Result<Vec<CredentialID>>>()?;

        let (challenge, state) =
            relying_party()?.start_passkey_registration(user.id, &user.email, &user.name, Some(known))?;
        let mut options = serde_json::to_value(challenge)?["publicKey"].take();
        // The device must keep the account with it, because the login page does not ask who is there.
        options["authenticatorSelection"]["residentKey"] = json!("required");
        options["authenticatorSelection"]["requireResidentKey"] = json!(true);

        let id = begin(&registration_of(user.id), &state).await?;
        Ok(Started { id, options })
    }
}

/// Keeps the passkey the actor's device made, once its answer checks out.
pub struct RegisterPasskeyAction;

impl RegisterPasskeyAction {
    pub async fn handle(&self, actor: &Actor, ceremony: &str, name: &str, answer: &str) -> laravel::Result<Passkey> {
        let user = actor.user();
        let state: PasskeyRegistration = end(&registration_of(user.id), ceremony).await?;
        let answer: RegisterPublicKeyCredential = parse(answer)?;
        let made = relying_party()?
            .finish_passkey_registration(&answer, &state)
            .map_err(not_verified)?;

        let credential_id = hex(made.cred_id());
        let passkey = db::transaction(async |_| {
            user.lock_unless_password_changed().await?.or_abort(401)?;
            let taken = Passkey::query().filter(Passkey::credential_id.eq(&credential_id));
            if taken.exists().await? {
                return Err(PasskeyError::AlreadyRegistered.into());
            }
            // Looked at again, now that the lock holds back others being added.
            if Passkey::query().filter(Passkey::user_id.eq(user.id)).count().await? >= MAX_PER_ACCOUNT {
                return Err(PasskeyError::TooMany.into());
            }
            let added = SecurityChange::PasskeyAdded { name: name.to_string() };
            tell(user, added).await?;
            create!(Passkey {
                user_id: user.id,
                name,
                credential_id,
                credential: serde_json::to_value(&made)?,
            })
            .await
        })
        .await?;
        tracing::info!(user.id = %user.id, passkey.id = %passkey.id, "Passkey added");
        Ok(passkey)
    }
}

/// Removes one of the actor's passkeys. Another user's looks missing.
pub struct DeletePasskeyAction;

impl DeletePasskeyAction {
    pub async fn handle(&self, actor: &Actor, id: Uuid) -> laravel::Result<()> {
        db::transaction(async |_| {
            let passkey = Passkey::query()
                .filter(Passkey::user_id.eq(actor.user().id))
                .find_or_fail(id)
                .await?;
            let name = passkey.name.clone();
            passkey.delete().await?;
            tell(actor.user(), SecurityChange::PasskeyRemoved { name }).await
        })
        .await?;
        tracing::info!(user.id = %actor.user().id, passkey.id = %id, "Passkey removed");
        Ok(())
    }
}

/// Removes every passkey of `owner`, so nobody who added one gets in after a password reset.
pub struct DeleteAllPasskeysAction;

impl DeleteAllPasskeysAction {
    pub async fn handle(&self, owner: &User) -> laravel::Result<()> {
        db::transaction(async |_| {
            let passkeys = Passkey::query().filter(Passkey::user_id.eq(owner.id)).get().await?;
            for passkey in passkeys {
                passkey.delete().await?;
            }
            Ok(())
        })
        .await?;
        tracing::info!(user.id = %owner.id, "All passkeys removed");
        Ok(())
    }
}

/// What a passkey is asked for. An answer to one does for no other.
#[derive(Debug, Clone, Copy)]
pub enum PasskeyPurpose {
    SignIn,
    /// Confirming that this user, who is signed in, is still there.
    Confirm(Uuid),
}

impl PasskeyPurpose {
    fn kind(self) -> String {
        match self {
            Self::SignIn => "sign-in".to_string(),
            Self::Confirm(user) => format!("confirm:{user}"),
        }
    }
}

/// Asks whoever is there for a passkey, without asking who they are.
pub struct StartPasskeySignInAction;

impl StartPasskeySignInAction {
    pub async fn handle(&self, purpose: PasskeyPurpose) -> laravel::Result<Started> {
        let (challenge, state) = relying_party()?.start_discoverable_authentication()?;
        let options = serde_json::to_value(challenge)?["publicKey"].take();

        let id = begin(&purpose.kind(), &state).await?;
        Ok(Started { id, options })
    }
}

/// The passkey that answered, and its user. The device checked a fingerprint, a face, or a PIN, so this is two
/// factors by itself and no code is asked for after it.
pub struct VerifyPasskeyAction;

impl VerifyPasskeyAction {
    pub async fn handle(
        &self,
        purpose: PasskeyPurpose,
        ceremony: &str,
        answer: &str,
    ) -> laravel::Result<(User, Passkey)> {
        let state: DiscoverableAuthentication = end(&purpose.kind(), ceremony).await?;
        let answer: PublicKeyCredential = parse(answer)?;
        let relying_party = relying_party()?;
        let (user, credential_id) = relying_party
            .identify_discoverable_authentication(&answer)
            .map_err(not_verified)?;

        db::transaction(async |_| {
            // Locked, so two answers from a copied device cannot both pass the use counter.
            let passkey = Passkey::query()
                .filter(Passkey::user_id.eq(user))
                .filter(Passkey::credential_id.eq(hex(credential_id)))
                .lock_for_update()
                .first()
                .await?;
            let mut passkey = passkey.ok_or(PasskeyError::NotRegistered)?;
            let mut credential = credential(&passkey)?;

            let used = relying_party
                .finish_discoverable_authentication_v2(&answer, state, &credential)
                .map_err(not_verified)?;
            credential.update_credential(&used);
            update!(passkey {
                credential: serde_json::to_value(&credential)?,
                last_used_at: laravel::now(),
            })
            .await?;
            Ok((User::find_or_fail(user).await?, passkey))
        })
        .await
    }
}

/// Names the user, so a ceremony one started is not finished by another.
fn registration_of(user: Uuid) -> String {
    format!("registration:{user}")
}

fn credential(passkey: &Passkey) -> laravel::Result<webauthn::Passkey> {
    Ok(serde_json::from_value((*passkey.credential).clone())?)
}

fn parse<T: serde::de::DeserializeOwned>(answer: &str) -> laravel::Result<T> {
    serde_json::from_str(answer).map_err(|_| PasskeyError::NotVerified.into())
}

/// The reason goes to the log; whoever sent it learns only that it failed.
fn not_verified(reason: webauthn::WebauthnError) -> PasskeyError {
    tracing::warn!(%reason, "Passkey not verified");
    PasskeyError::NotVerified
}
