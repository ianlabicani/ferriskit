//! Running `git` and `gh` for the workflow commands. Every call goes through `laravel::process`,
//! so a test fakes them all with `process::fake`.

use std::io::ErrorKind;

use laravel::Error;
use laravel::process::{Process, ProcessResult};
use laravel::time::ToSpan;

/// Runs a program and returns its result, whatever its exit code.
pub async fn run(command: &[&str]) -> laravel::Result<ProcessResult> {
    Process::new(command.iter().copied()).timeout(10.minutes()).run().await
}

/// `git <args>`'s output, trimmed, or an error saying what it was doing.
pub async fn git(args: &[&str], doing: &str) -> laravel::Result<String> {
    expect("git", args, doing).await
}

/// `gh <args>`'s output, trimmed, or an error saying what it was doing.
pub async fn gh(args: &[&str], doing: &str) -> laravel::Result<String> {
    expect("gh", args, doing).await
}

async fn expect(program: &str, args: &[&str], doing: &str) -> laravel::Result<String> {
    let result = run(&[&[program], args].concat()).await?;
    if result.failed() {
        let reason = result.error_output().trim().to_string();
        return Err(Error::msg(format!("{program} failed while {doing}: {reason}")));
    }

    Ok(result.output().trim().to_string())
}

/// Whether `git <args>` exits with 0, for the questions git answers with its exit code.
pub async fn git_agrees(args: &[&str]) -> laravel::Result<bool> {
    Ok(run(&[&["git"], args].concat()).await?.successful())
}

/// Whether a program can be started at all.
pub async fn installed(program: &str) -> bool {
    match run(&[program, "--version"]).await {
        Ok(_) => true,
        Err(error) => !error
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io| io.kind() == ErrorKind::NotFound),
    }
}

/// `owner/name` of the origin remote, when it is on GitHub.
pub async fn github_repository() -> laravel::Result<Option<String>> {
    let remote = run(&["git", "remote", "get-url", "origin"]).await?;

    Ok(remote.successful().then(|| repository_in(&remote.output())).flatten())
}

fn repository_in(url: &str) -> Option<String> {
    let (_, path) = url.trim().split_once("github.com")?;
    let path = path.trim_start_matches([':', '/']).trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);

    (path.split('/').count() == 2 && !path.starts_with('/')).then(|| path.to_string())
}

/// Fails unless `gh` can work on the origin repository, and returns that repository.
pub async fn ready_github() -> laravel::Result<String> {
    if !installed("gh").await {
        return Err(Error::msg("gh is not installed (https://cli.github.com)."));
    }
    let repository = github_repository()
        .await?
        .ok_or_else(|| Error::msg("The origin remote is not on GitHub."))?;
    if run(&["gh", "auth", "status"]).await?.failed() {
        return Err(Error::msg("gh is not signed in: run `gh auth login`."));
    }

    Ok(repository)
}

/// `<from>..<to>` as its two ends. An empty `to` is `HEAD`; `...` is refused.
pub fn range_ends(range: &str) -> laravel::Result<(&str, &str)> {
    range
        .split_once("..")
        .filter(|(from, to)| !from.is_empty() && !from.starts_with('-') && !to.starts_with(['.', '-']))
        .filter(|(_, to)| !to.contains(".."))
        .map(|(from, to)| (from, if to.is_empty() { "HEAD" } else { to }))
        .ok_or_else(|| {
            Error::msg(format!(
                "The range takes the form <from>..<to>, such as 1a2b3c4..5d6e7f8; got \"{range}\"."
            ))
        })
}

/// The first seven characters of a commit.
pub fn short(sha: &str) -> &str {
    sha.get(..7).unwrap_or(sha)
}

/// How long ago a Unix timestamp was, in seconds.
pub fn seconds_since(timestamp: i64) -> i64 {
    laravel::now().timestamp().as_second() - timestamp
}

#[cfg(test)]
mod tests {
    use super::{range_ends, repository_in};

    #[test]
    fn a_github_remote_names_its_repository() {
        for url in [
            "git@github.com:acme/shop.git\n",
            "https://github.com/acme/shop",
            "https://github.com/acme/shop.git",
            "ssh://git@github.com/acme/shop.git",
        ] {
            assert_eq!(repository_in(url).as_deref(), Some("acme/shop"), "{url}");
        }
        assert_eq!(repository_in("git@gitlab.com:acme/shop.git"), None);
    }

    #[test]
    fn a_range_has_two_ends() {
        assert_eq!(range_ends("a..b").unwrap(), ("a", "b"));
        assert_eq!(range_ends("a..").unwrap(), ("a", "HEAD"));
        for refused in ["a", "..b", "a...b", "a..b..c", "--output=x..b", "a..--b"] {
            assert!(range_ends(refused).is_err(), "{refused}");
        }
    }
}
