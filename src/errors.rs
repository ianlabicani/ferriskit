//! What every feature's error enum implements. See `.ai/rules/domain.md`.

use laravel::validation::InvalidInput;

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
