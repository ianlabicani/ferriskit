//! The second step of an API login, for an account with two-factor on.

use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::features::accounts::CompleteApiLoginAction;
use crate::features::two_factor::TwoFactorAnswer;
use crate::http::resources::IssuedTokenResource;

/// One or the other: a code from the app, or a recovery code.
#[laravel::input]
#[validate(anyone)]
pub struct StoreTwoFactorChallenge {
    #[validate(required, max_length(100))]
    challenge_token: String,
    #[validate(required_without(recovery_code), max_length(6))]
    code: Option<String>,
    #[validate(max_length(50))]
    recovery_code: Option<String>,
}

pub async fn store(Valid(input): Valid<StoreTwoFactorChallenge>) -> laravel::Result<Created<IssuedTokenResource>> {
    let answer = TwoFactorAnswer::from_fields(input.code, input.recovery_code);

    let Some(token) = CompleteApiLoginAction.handle(&input.challenge_token, &answer).await? else {
        invalid!(challenge_token => "This login ended or was already completed. Log in again.");
    };

    Ok(Created(IssuedTokenResource::new(&token)?))
}
