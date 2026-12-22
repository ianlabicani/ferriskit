use laravel::config::Section;

/// The proxies whose word for a visitor's address is taken, as addresses or networks separated by commas.
/// Without them, everyone behind a proxy shares one rate limit. Laravel Cloud's is trusted without this.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES")]
    trusted: Option<String>,
}

impl Proxies {
    /// # Panics
    ///
    /// When the list trusts every address, which would let a visitor name a new one for each guess.
    pub fn trusted(&self) -> Vec<&str> {
        let listed = self.trusted.as_deref().unwrap_or_default().split(',');
        let proxies: Vec<&str> = listed.map(str::trim).filter(|proxy| !proxy.is_empty()).collect();
        for proxy in &proxies {
            assert!(
                *proxy != "*" && !proxy.ends_with("/0"),
                "TRUSTED_PROXIES trusts everyone with `{proxy}`; name only your proxies' own addresses"
            );
        }
        proxies
    }
}
