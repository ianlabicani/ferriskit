use laravel::config::Section;

/// Claude's and ChatGPT's own sites.
const ALWAYS: [&str; 2] = ["https://claude.ai", "https://chatgpt.com"];

/// Where an app that registered itself may be answered, besides a program on the user's computer. Any
/// site could otherwise call itself Claude and ask users to approve it. `TRUSTED_APPS` adds sites, as
/// `https://app.example.com`, and apps with a scheme of their own, as `com.example.app://`.
#[derive(Debug, Clone, Section)]
pub struct TrustedApps {
    #[env("TRUSTED_APPS")]
    added: Option<String>,
}

impl TrustedApps {
    /// # Panics
    ///
    /// When an entry is not exactly one site or app, since a mistyped one would trust nobody, or too many.
    pub fn listed(&self) -> Vec<&str> {
        let added = self.added.as_deref().unwrap_or_default().split(',');
        let added: Vec<&str> = added.map(str::trim).filter(|entry| !entry.is_empty()).collect();
        for entry in &added {
            assert!(
                is_one_site_or_app(entry),
                "TRUSTED_APPS cannot read `{entry}`; write a site as `https://app.example.com`, in lowercase and \
                 without a path, or an app as `com.example.app://`"
            );
        }
        ALWAYS.into_iter().chain(added).collect()
    }
}

fn is_one_site_or_app(entry: &str) -> bool {
    let plain = |text: &str, also: &str| {
        text.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || also.contains(c))
    };
    match entry.split_once("://") {
        Some(("https", site)) => {
            let (host, port) = site.split_once(':').unwrap_or((site, "443"));
            let number = port.parse::<u16>().is_ok_and(|number| number > 0);
            plain(host, ".-") && number && !port.starts_with('+')
        }
        Some((scheme, "")) => scheme.contains('.') && plain(scheme, "."),
        _ => false,
    }
}
