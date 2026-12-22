use hmac::{Hmac, KeyInit, Mac};
use laravel::str;
use sha1::Sha1;

const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// How long one code is shown, in seconds.
const STEP_SECONDS: i64 = 30;

/// 160 bits, the length RFC 4226 recommends, as base32 characters.
const SECRET_LENGTH: usize = 32;

/// The codes an authenticator app shows for one secret: RFC 6238, with SHA-1, six digits, and thirty
/// seconds, the only settings every app supports.
pub struct Totp<'a>(&'a str);

impl<'a> Totp<'a> {
    /// `secret` is base32, as the app's owner may have to type it.
    pub fn new(secret: &'a str) -> Self {
        Self(secret)
    }

    pub(super) fn generate_secret() -> String {
        let mut secret = String::new();
        while secret.len() < SECRET_LENGTH {
            // Random letters and digits without the ones base32 lacks are still random.
            let random = str::random(4 * SECRET_LENGTH);
            secret.extend(random.chars().filter(|c| BASE32.contains(&(*c as u8))));
        }
        secret.truncate(SECRET_LENGTH);
        secret
    }

    /// The code shown at `time`, in Unix seconds.
    pub fn code_at(&self, time: i64) -> String {
        self.code(time.div_euclid(STEP_SECONDS))
    }

    /// The step `code` belongs to, when it is shown now or was within one step, for clocks that
    /// differ and people who type slowly.
    pub(super) fn step_of(&self, code: &str, time: i64) -> Option<i64> {
        let now = time.div_euclid(STEP_SECONDS);
        [now, now - 1, now + 1]
            .into_iter()
            .find(|step| self.code(*step) == code)
    }

    fn code(&self, step: i64) -> String {
        let mac = Hmac::<Sha1>::new_from_slice(&decode_base32(self.0)).expect("HMAC takes a key of any length");
        let hash = mac.chain_update(step.to_be_bytes()).finalize().into_bytes();

        // RFC 4226, section 5.3: the last four bits say where to read 31 bits.
        let start = usize::from(hash[19] & 0x0f);
        let bits = u32::from_be_bytes([hash[start] & 0x7f, hash[start + 1], hash[start + 2], hash[start + 3]]);
        format!("{:06}", bits % 1_000_000)
    }
}

fn decode_base32(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() * 5 / 8);
    let (mut buffer, mut bits) = (0_u32, 0);
    for value in text
        .bytes()
        .filter_map(|c| BASE32.iter().position(|letter| *letter == c))
    {
        buffer = (buffer << 5) | value as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    bytes
}
