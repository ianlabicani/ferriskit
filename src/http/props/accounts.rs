use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
pub struct VerifyEmailProps {
    pub email: String,
}

/// The reset token stays in the page's URL (`/reset-password/{token}`), where the page reads it: props
/// never carry a token.
#[derive(Serialize, TS)]
pub struct ResetPasswordProps {
    pub email: String,
}

/// The account itself is the shared `auth.user`; repeating its `name` here would overwrite the
/// shared app `name`.
#[derive(Serialize, TS)]
pub struct ProfileEditProps {
    pub can: ProfileAbilities,
}

#[derive(Serialize, TS)]
pub struct ProfileAbilities {
    pub delete: bool,
}
