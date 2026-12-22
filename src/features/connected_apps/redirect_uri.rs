use crate::config::trusted_apps::TrustedApps;

/// Apps on a user's computer that open links of their own instead of a web address. A scheme with a
/// dot in it, such as `com.example.app`, belongs to its domain's owner, who must be trusted by name.
const APP_SCHEMES: [&str; 4] = ["claude", "cursor", "vscode", "vscode-insiders"];

const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// Where an app gets its answer: an `https` address, one on the user's own computer, or an app's own
/// scheme. It reads fewer addresses than a browser does, so the two can never disagree on the host.
#[derive(Debug, PartialEq, Eq)]
pub struct RedirectUri<'a> {
    scheme: &'a str,
    host: &'a str,
    port: Option<&'a str>,
    rest: &'a str,
}

impl<'a> RedirectUri<'a> {
    pub fn parse(uri: &'a str) -> Option<Self> {
        let plain = |character: char| character.is_ascii_graphic() && !r#"\#@"<>`{}|^"#.contains(character);
        if uri.len() > 2000 || !uri.chars().all(plain) {
            return None;
        }
        let (scheme, after) = uri.split_once("://")?;
        let (authority, rest) = after.split_at(after.find(['/', '?']).unwrap_or(after.len()));
        let port_at = authority.rfind(':').filter(|at| !authority[*at..].contains(']'));
        let (host, port) = match port_at {
            Some(at) => (&authority[..at], Some(&authority[at + 1..])),
            None => (authority, None),
        };
        let named = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
        let numbered = port.is_none_or(|port| port.parse::<u16>().is_ok());
        let allowed = match scheme {
            "https" => named,
            "http" => LOOPBACK.contains(&host),
            _ => named && (APP_SCHEMES.contains(&scheme) || is_domain_scheme(scheme)),
        };
        (allowed && numbered).then_some(Self {
            scheme,
            host,
            port,
            rest,
        })
    }

    /// Whether an app registered with `self` may be answered at `asked`. A program on the user's
    /// computer listens on whatever port is free, so there the port may differ (RFC 8252, 7.3).
    pub fn matches(&self, asked: &Self) -> bool {
        let same_port = self.port == asked.port || self.scheme == "http";
        same_port && (self.scheme, self.host, self.rest) == (asked.scheme, asked.host, asked.rest)
    }

    /// Whether an app may be answered here at all: on the user's own computer, or at a site or app in
    /// [`TrustedApps`]. Exact, so neither `claude.ai.evil.test` nor another port passes.
    pub fn is_trusted(&self) -> bool {
        let owner = match (self.scheme, self.port) {
            ("http", _) => return true,
            (scheme, _) if APP_SCHEMES.contains(&scheme) => return true,
            ("https", Some(port)) => format!("https://{}:{port}", self.host),
            ("https", None) => format!("https://{}", self.host),
            (scheme, _) => format!("{scheme}://"),
        };
        let config = laravel::config();
        config.section::<TrustedApps>().listed().contains(&owner.as_str())
    }

    /// The part that tells a person where they will be sent.
    pub fn destination(&self) -> String {
        match (self.scheme, self.port) {
            ("http", _) => "a program on this computer".to_string(),
            ("https", Some(port)) => format!("{}:{port}", self.host),
            ("https", None) => self.host.to_string(),
            (scheme, _) => format!("the {scheme} app on this computer"),
        }
    }
}

fn is_domain_scheme(scheme: &str) -> bool {
    let word = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    scheme.contains('.') && scheme.starts_with(|c: char| c.is_ascii_lowercase()) && scheme.split('.').all(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_takes_web_addresses_programs_on_this_computer_and_app_schemes() {
        for (uri, destination) in [
            ("https://claude.ai/api/mcp/auth_callback", "claude.ai"),
            ("https://partner.test:8443/cb?from=app", "partner.test:8443"),
            ("http://localhost:33418/callback", "a program on this computer"),
            ("http://[::1]:80/", "a program on this computer"),
            (
                "cursor://anysphere.cursor-mcp/oauth/callback",
                "the cursor app on this computer",
            ),
            ("com.example.app://callback", "the com.example.app app on this computer"),
        ] {
            assert_eq!(
                RedirectUri::parse(uri).map(|uri| uri.destination()).as_deref(),
                Some(destination),
                "{uri}"
            );
        }
    }

    #[test]
    fn it_refuses_scripts_plain_http_and_addresses_read_two_ways() {
        for uri in [
            "javascript://example.com/%0aalert(1)",
            "data://text/html",
            "file://host/etc/passwd",
            "http://example.com/cb",
            "http://localhost.evil.test/cb",
            "https://",
            "https:///evil.test",
            "https://good.test@evil.test/",
            r"https://evil.test\@good.test/",
            "https://good.test/#fragment",
            "https://good.test/a b",
            "https://good.test:port/",
            "HTTPS://good.test/",
            "/callback",
        ] {
            assert_eq!(RedirectUri::parse(uri), None, "{uri}");
        }
    }

    #[test]
    fn only_the_port_of_a_program_on_this_computer_may_differ() {
        let matches = |registered, asked| {
            RedirectUri::parse(registered)
                .unwrap()
                .matches(&RedirectUri::parse(asked).unwrap())
        };

        assert!(matches("http://127.0.0.1:1000/cb", "http://127.0.0.1:2000/cb"));
        assert!(!matches("http://127.0.0.1:1000/cb", "http://127.0.0.1:1000/other"));
        assert!(!matches("https://a.test/cb", "https://a.test:8443/cb"));
        assert!(!matches("https://a.test/cb", "https://a.test/cb/more"));
        assert!(!matches("https://a.test/cb", "https://b.test/cb"));
    }
}
