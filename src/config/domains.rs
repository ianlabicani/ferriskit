use laravel::config::{Config, Section};

/// The optional split between the public site and the signed-in app. When both name different hosts,
/// the landing page and the public MCP server answer on the public one, and everything else on the
/// app's. Unset, or the same, everything shares one host.
#[derive(Debug, Clone, Section)]
pub struct Domains {
    #[env("PUBLIC_DOMAIN")]
    pub public: Option<String>,
    #[env("APP_DOMAIN")]
    pub app: Option<String>,
}

impl Domains {
    /// The public host and the app's, when they differ.
    pub fn split(&self) -> Option<(&str, &str)> {
        match (self.public.as_deref(), self.app.as_deref()) {
            (Some(public), Some(app)) if !public.is_empty() && !app.is_empty() && public != app => Some((public, app)),
            _ => None,
        }
    }
}

/// An absolute URL on the app's host, with `APP_URL`'s scheme and port.
pub fn app_url(config: &Config, path: &str) -> String {
    let split = config.section::<Domains>().split();
    url_on(config, split.map(|(_, app)| app), path)
}

/// An absolute URL on the public site's host, with `APP_URL`'s scheme and port.
pub fn public_url(config: &Config, path: &str) -> String {
    let split = config.section::<Domains>().split();
    url_on(config, split.map(|(public, _)| public), path)
}

fn url_on(config: &Config, domain: Option<&str>, path: &str) -> String {
    let base = config.app.url.to_string();
    let base = base.trim_end_matches('/');
    let Some(domain) = domain else {
        return format!("{base}{path}");
    };
    let (scheme, host) = base.split_once("://").unwrap_or(("https", base));
    let port = host
        .rsplit_once(':')
        .map_or(String::new(), |(_, port)| format!(":{port}"));
    format!("{scheme}://{domain}{port}{path}")
}
