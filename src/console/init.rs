//! `init`: gives a project made from FerrisKit its own name. Everything it changes is a line it can
//! show in `git diff`.

use std::fs;
use std::path::Path;

use laravel::Error;
use laravel::console::{Console, command};

/// The database `.env.example` starts with. Any other is the developer's own, and is kept.
const STARTER_DATABASE: &str = "/laravel";

/// Name a new project: its .env files, its package, and its database.
#[command("init")]
pub async fn init(
    /// The app's name, such as "Acme Shop".
    #[arg(long)]
    name: Option<String>,
    /// Where it runs locally.
    #[arg(long, default_value = "http://localhost:8000")]
    url: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => console.ask("What is the app called?").required(true).await?,
    };
    match rename(&laravel::config().app.base_path, &name, &url) {
        Ok(package) => {
            console.success(format!("This is {name} now. Its package is {package}."));
            console.info("Read `git diff`, then create its database and run `laravel migrate:fresh --seed`.");
            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}

/// Checks everything before writing anything, and returns the package's name.
fn rename(base: &Path, name: &str, url: &str) -> laravel::Result<String> {
    let name = name.trim();
    let package = kebab(name);
    if !package.starts_with(|first: char| first.is_ascii_lowercase()) {
        return Err(Error::msg("The name must start with a letter from a to z."));
    }
    if name.contains(['\n', '\r']) || url.contains(char::is_whitespace) || !url.starts_with("http") {
        return Err(Error::msg(
            "The name must fit on one line, and the URL must start with http.",
        ));
    }

    let manifest = base.join("Cargo.toml");
    let mut writes = vec![(
        manifest.clone(),
        package_name(&fs::read_to_string(&manifest)?, &package)?,
    )];
    for file in [".env.example", ".env"] {
        let path = base.join(file);
        if path.exists() {
            writes.push((path.clone(), env(&fs::read_to_string(&path)?, name, url, &package)));
        }
    }
    for (path, contents) in writes {
        fs::write(path, contents)?;
    }
    Ok(package)
}

fn env(contents: &str, name: &str, url: &str, package: &str) -> String {
    let quoted = name.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$");
    let mut lines: Vec<String> = Vec::new();
    for line in contents.lines() {
        lines.push(if line.starts_with("APP_NAME=") {
            format!("APP_NAME=\"{quoted}\"")
        } else if line.starts_with("APP_URL=") {
            format!("APP_URL={url}")
        } else if let Some(server) = line
            .strip_prefix("DATABASE_URL=")
            .and_then(|value| value.strip_suffix(STARTER_DATABASE))
        {
            format!("DATABASE_URL={server}/{}", package.replace('-', "_"))
        } else {
            line.to_string()
        });
    }
    lines.join("\n") + "\n"
}

/// Renames the package, whose `name` is the first in the manifest. The library stays `app`.
fn package_name(manifest: &str, package: &str) -> laravel::Result<String> {
    let line = manifest
        .lines()
        .find(|line| line.starts_with("name = "))
        .ok_or_else(|| Error::msg("Cargo.toml has no package name."))?;
    Ok(manifest.replacen(line, &format!("name = \"{package}\""), 1))
}

fn kebab(name: &str) -> String {
    name.to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::{env, package_name, rename};

    const ENV: &str = "APP_NAME=Laravel\nAPP_KEY=base64:abc\nAPP_URL=http://localhost:8000\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\n";

    #[test]
    fn the_env_file_gets_the_name_the_url_and_a_database() {
        assert_eq!(
            env(ENV, "Acme Shop", "http://acme.test", "acme-shop"),
            "APP_NAME=\"Acme Shop\"\nAPP_KEY=base64:abc\nAPP_URL=http://acme.test\nDATABASE_URL=postgres://postgres@127.0.0.1/acme_shop\n"
        );
    }

    #[test]
    fn a_database_the_developer_chose_is_kept() {
        let chosen = "DATABASE_URL=postgres://me@db/orders\n";
        assert_eq!(env(chosen, "Acme", "http://a.test", "acme"), chosen);
    }

    #[test]
    fn quotes_dollars_and_backslashes_survive() {
        assert_eq!(
            env("APP_NAME=x\n", r#"Shop $1 "Roasters" \ Co"#, "http://a.test", "shop"),
            "APP_NAME=\"Shop \\$1 \\\"Roasters\\\" \\\\ Co\"\n"
        );
    }

    #[test]
    fn the_package_is_renamed_and_the_library_is_not() {
        let manifest = "[package]\nname = \"ferriskit\"\n\n[lib]\nname = \"app\"\n";
        assert_eq!(
            package_name(manifest, "acme-shop").unwrap(),
            "[package]\nname = \"acme-shop\"\n\n[lib]\nname = \"app\"\n"
        );
    }

    #[test]
    fn a_name_without_a_letter_changes_nothing() {
        let base = std::env::temp_dir().join(format!("ferriskit-init-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join(".env"), ENV).unwrap();

        assert!(rename(&base, "123", "http://a.test").is_err());
        assert_eq!(std::fs::read_to_string(base.join(".env")).unwrap(), ENV);
        std::fs::remove_dir_all(&base).unwrap();
    }
}
