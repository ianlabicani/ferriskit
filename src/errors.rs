//! What every feature's error enum implements. See `.ai/rules/domain.md`.

use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

/// A broken business rule, reported against the form field it concerns.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a domain error",
    note = "give each variant a field in `impl DomainError for {Self}`; the canonical example is `AccessControlError` in src/features/access_control/errors.rs"
)]
pub trait DomainError: std::error::Error {
    /// The input field the user should change, such as `name` or `roles`.
    fn field(&self) -> &'static str;

    /// The same failure as a validation error on [`field`](Self::field), so a form shows it under
    /// that field and an API client gets it in a `422`'s `errors`.
    fn invalid_input(&self) -> InvalidInput {
        InvalidInput::new().with(self.field(), self.to_string())
    }
}

/// Answers a broken rule like a failed validation on its field: a browser goes back to the form
/// with the message under that field, and an API client gets a `422` with `errors`. `app.rs`
/// registers it once per feature error: `errors.render(domain_error::<AccessControlError>)`.
pub fn domain_error<E: DomainError>(error: &E, request: &Request, _: StatusCode) -> Option<Response> {
    let invalid = error.invalid_input();
    if request.wants_json() {
        let body = json!({ "message": error.to_string(), "errors": invalid.errors() });
        return Some((StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response());
    }

    Some(Redirect::back().with_errors(invalid).into_response())
}

/// An Inertia form whose CSRF token expired goes back to the page with a notice, instead of
/// Laravel's `403` page. See `docs/inertia.md`, "Expired pages".
pub fn expired_page(_: &TokenMismatch, request: &Request, _: StatusCode) -> Option<Redirect> {
    request.header("X-Inertia")?;

    Some(
        Redirect::back()
            .status(303)
            .with("status", "The page expired. Please try again."),
    )
}
