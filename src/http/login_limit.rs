use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

const LIMIT: Limit = Limit::per_minute(5);

/// From all addresses together, so many of them are not a way around the first limit. Loose, because
/// it holds up the owner too, who can still use a passkey or reset the password.
const ACCOUNT: Limit = Limit::per_hour(100);

/// Five failed logins a minute for one address from one IP, counted together for the web and the API,
/// so neither is a way around the other.
pub struct LoginLimit(String);

impl LoginLimit {
    /// Counts a try before its password is checked, so that tries sent at once cannot all pass. Refuses
    /// with a 429 when the limit is spent.
    pub async fn check(email: &str, request: &Request) -> laravel::Result<Self> {
        let key = format!("login:{email}|{}", request.ip());
        rate_limit::attempt(&key, LIMIT).await??;
        rate_limit::attempt(&format!("login:{email}"), ACCOUNT).await??;
        Ok(Self(key))
    }

    /// Forgets the tries from this address, once a password was right.
    pub async fn clear(&self) -> laravel::Result<()> {
        rate_limit::clear(&self.0).await?;
        Ok(())
    }
}
