use laravel::config::Section;

/// The account the AccessControl bootstrap protects as the first super admin.
#[derive(Debug, Clone, Section)]
pub struct SuperAdmin {
    #[env("SUPER_ADMIN_NAME", default = "Super Admin")]
    pub name: String,
    #[env("SUPER_ADMIN_EMAIL")]
    pub email: Option<String>,
    #[env("SUPER_ADMIN_PASSWORD")]
    pub password: Option<String>,
}

impl SuperAdmin {
    /// The email and password to bootstrap with. Outside production they fall back to
    /// `admin@example.com` and `password`; production must set both.
    pub fn credentials(&self, production: bool) -> laravel::Result<(&str, &str)> {
        match (self.email.as_deref(), self.password.as_deref()) {
            (Some(email), Some(password)) => Ok((email, password)),
            _ if production => Err(laravel::Error::msg(
                "set SUPER_ADMIN_EMAIL and SUPER_ADMIN_PASSWORD before seeding AccessControl in production",
            )),
            (email, password) => Ok((email.unwrap_or("admin@example.com"), password.unwrap_or("password"))),
        }
    }
}
