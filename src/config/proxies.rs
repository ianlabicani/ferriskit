use laravel::config::Section;

/// The proxies whose word for a visitor's address is taken, as addresses or networks separated by commas.
/// Without them, everyone behind a proxy shares one rate limit. Laravel Cloud's is trusted without this.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES")]
    trusted: Option<String>,
}

impl Proxies {
    pub fn trusted(&self) -> Vec<&str> {
        let listed = self.trusted.as_deref().unwrap_or_default().split(',');
        listed.map(str::trim).filter(|proxy| !proxy.is_empty()).collect()
    }
}
