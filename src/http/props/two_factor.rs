use qrcode::QrCode;
use qrcode::render::svg;
use serde::Serialize;
use ts_rs::TS;

use crate::http::percent_encoding::percent_encode;

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorEditProps {
    pub enabled: bool,
    pub recovery_codes_left: usize,
    /// Set while the owner still has to show that their app works.
    pub setup: Option<TwoFactorSetup>,
}

/// What an authenticator app needs, to scan or to type. The page is behind a password confirmation.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorSetup {
    /// An SVG image.
    pub qr_code: String,
    pub key: String,
}

impl TwoFactorSetup {
    pub fn new(app_name: &str, email: &str, secret: &str) -> laravel::Result<Self> {
        let (issuer, account) = (percent_encode(app_name), percent_encode(email));
        let uri = format!("otpauth://totp/{issuer}:{account}?secret={secret}&issuer={issuer}");
        let qr_code = QrCode::new(uri)?
            .render::<svg::Color<'_>>()
            .min_dimensions(200, 200)
            .build();
        Ok(Self {
            qr_code,
            key: secret.to_string(),
        })
    }
}

/// Flashed once as `newRecoveryCodes` after they are made, for their owner to keep.
#[derive(Serialize, TS)]
pub struct NewRecoveryCodes {
    pub codes: Vec<String>,
}
