use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

const LIMIT: Limit = Limit::per_minute(5);

/// Five failed logins a minute for one address from one IP, counted together for the web and the API,
/// so neither is a way around the other.
pub struct LoginLimit(String);

impl LoginLimit {
    /// Refuses with a 429 when the limit is already spent.
    pub async fn check(email: &str, request: &Request) -> laravel::Result<Self> {
        let key = format!("login:{email}|{}", request.ip());
        rate_limit::check(&key, LIMIT).await??;
        Ok(Self(key))
    }

    pub async fn hit(&self) -> laravel::Result<()> {
        rate_limit::hit(&self.0, LIMIT).await?;
        Ok(())
    }

    pub async fn clear(&self) -> laravel::Result<()> {
        rate_limit::clear(&self.0).await?;
        Ok(())
    }
}
