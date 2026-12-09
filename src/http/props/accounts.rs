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

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProfileEditProps {
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub can: ProfileAbilities,
}

#[derive(Serialize, TS)]
pub struct ProfileAbilities {
    pub delete: bool,
}
