use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
pub struct VerifyEmailProps {
    pub email: String,
}
