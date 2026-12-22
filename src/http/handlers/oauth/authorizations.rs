//! The page where a user approves or denies an app. A request it cannot trust is answered here, with
//! an error page: anyone can register an app, so sending the user on would let anyone borrow the
//! app's address for a link to theirs.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::config::domains::app_url;
use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::connected_apps::{AppClientQuery, ApproveAppAction, RedirectUri};
use crate::http::props::{AppAuthorizeProps, AppRequest};

/// What an app asks for in the address it opens.
#[laravel::query]
pub struct Asked {
    response_type: Option<String>,
    client_id: Option<Uuid>,
    redirect_uri: Option<String>,
    state: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
    resource: Option<String>,
}

/// The same request, sent back by the page with the user's answer.
#[laravel::input]
#[validate(authenticated)]
pub struct Answer {
    client_id: Uuid,
    #[validate(required, max_length(2000))]
    redirect_uri: String,
    #[validate(max_length(4000))]
    state: Option<String>,
    #[validate(required, max_length(43))]
    code_challenge: String,
}

pub async fn create(actor: Actor, Query(asked): Query<Asked>) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let request = asked.checked()?;
    let client = AppClientQuery.handle(request.client_id, &request.redirect_uri).await?;
    let client =
        client.ok_or_else(|| refused("This app is not registered here, or asked to be answered elsewhere."))?;

    Ok(inertia::render(
        "OAuth/Authorize",
        AppAuthorizeProps {
            app_name: client.name.clone(),
            destination: RedirectUri::parse(&request.redirect_uri)
                .map(|uri| uri.destination())
                .unwrap_or_default(),
            request,
        },
    ))
}

pub async fn store(actor: Actor, Valid(answer): Valid<Answer>) -> laravel::Result<Response> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let grant = ApproveAppAction
        .handle(&actor, answer.client_id, &answer.redirect_uri, &answer.code_challenge)
        .await?;
    let grant = grant.ok_or_else(|| refused("This app is not registered here."))?;

    answer.send(&[("code", &grant.code()?)])
}

pub async fn destroy(actor: Actor, Valid(answer): Valid<Answer>) -> laravel::Result<Response> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let client = AppClientQuery.handle(answer.client_id, &answer.redirect_uri).await?;
    client.ok_or_else(|| refused("This app is not registered here."))?;

    answer.send(&[("error", "access_denied")])
}

impl Asked {
    /// The request, once every part this server insists on is there.
    fn checked(self) -> laravel::Result<AppRequest> {
        if self.response_type.as_deref() != Some("code") {
            return Err(refused("The app asked for a kind of sign-in that is not offered here."));
        }
        // PKCE always: without it, whoever sees the code in passing could use it.
        let challenge = self.code_challenge.filter(|challenge| is_s256(challenge));
        let (Some("S256"), Some(code_challenge)) = (self.code_challenge_method.as_deref(), challenge) else {
            return Err(refused("The app did not protect its request (PKCE with S256)."));
        };
        let server = app_url(&laravel::config(), "/mcp");
        if self
            .resource
            .is_some_and(|resource| resource.trim_end_matches('/') != server)
        {
            return Err(refused("The app asked for access to something else."));
        }
        let (Some(client_id), Some(redirect_uri)) = (self.client_id, self.redirect_uri) else {
            return Err(refused("The app did not say who it is, or where to answer it."));
        };
        Ok(AppRequest {
            client_id,
            redirect_uri,
            state: self.state,
            code_challenge,
        })
    }
}

impl Answer {
    /// Sends the browser to the app with the outcome. A full page load, because the address is
    /// another site's or another program's.
    fn send(&self, outcome: &[(&str, &str)]) -> laravel::Result<Response> {
        let issuer = app_url(&laravel::config(), "");
        let mut location = self.redirect_uri.clone();
        let state = self.state.as_deref().map(|state| ("state", state));
        let parameters = outcome.iter().copied().chain(state).chain([("iss", issuer.as_str())]);
        for (name, value) in parameters {
            location.push(if location.contains('?') { '&' } else { '?' });
            location.push_str(&format!("{name}={}", percent_encode(value)));
        }
        Ok(inertia::location(location)?.into_response())
    }
}

fn refused(why: &str) -> laravel::Error {
    laravel::abort_with(400, why)
}

/// Whether it could be a SHA-256 in unpadded base64url.
fn is_s256(challenge: &str) -> bool {
    challenge.len() == 43 && challenge.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
}

fn percent_encode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut encoded, byte| {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => encoded.push(byte.into()),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
        encoded
    })
}
