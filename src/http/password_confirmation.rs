//! Typing the password again before changing how the account is signed in to, so a browser left open
//! is not enough to do it.

use laravel::axum::http::Method;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::config::domains::app_url;
use crate::http::handlers::password_confirmations;
use crate::models::User;

/// Where `Redirect::intended` looks.
const INTENDED: &str = "url.intended";

const CONFIRMED: &str = "password_confirmation";

/// How long one confirmation lasts, as in Laravel.
const HOURS: i64 = 3;

/// Names the user, so signing in as someone else in the same session doesn't inherit it.
#[derive(Serialize, Deserialize)]
struct Confirmation {
    user: Uuid,
    ends_at: Timestamp,
}

pub fn remember(session: &Session, user: &User) {
    let confirmation = Confirmation {
        user: user.id,
        ends_at: laravel::now().timestamp() + HOURS.hours(),
    };
    session.put(CONFIRMED, confirmation);
}

/// Asks for the password first, then returns to the page. A client that expects JSON gets a 423, as
/// in Laravel.
#[middleware]
pub async fn require_password_confirmation(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let session = request.session()?;
    let confirmed = session.get::<Confirmation>(CONFIRMED).is_some_and(|given| {
        user.is_some_and(|user| user.id == given.user) && laravel::now().timestamp() < given.ends_at
    });
    if confirmed {
        return Ok(next.run(request).await);
    }
    if request.expects_json() {
        return Err(laravel::abort_with(423, "Password confirmation required."));
    }
    // A change is never repeated without its form, so it goes back to the page it came from.
    let page = if *request.method() == Method::GET {
        Some(request.full_url())
    } else {
        let home = app_url(&laravel::config(), "/");
        let from = request.header("referer").map(str::to_string);
        from.filter(|page| page.starts_with(&home))
    };
    if let Some(page) = page {
        session.put(INTENDED, page);
    }
    Ok(redirect!(password_confirmations::create).status(303).into_response())
}
