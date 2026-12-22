use laravel::auth::EmailVerification;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::prelude::*;

use crate::features::accounts::RegisterApiUserAction;
use crate::http::resources::IssuedTokenResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required, max_length(255))]
    device_name: String,
}

pub async fn store(
    verification: EmailVerification<User>,
    Valid(input): Valid<Register>,
) -> laravel::Result<Created<IssuedTokenResource>> {
    let (user, token) = RegisterApiUserAction
        .handle(&input.name, &input.email, &input.password, &input.device_name)
        .await?;

    verification.send_link(&user).await?;

    Ok(Created(IssuedTokenResource::new(&token)?))
}
