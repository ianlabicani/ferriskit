use laravel::config::Section;
use laravel::console::{Console, command};

use super::git::{gh, git, ready_github, seconds_since, short};
use super::review::STATUS;
use crate::config::workflow::Workflow;

pub const GRACE_MINUTES: i64 = 45;

/// Fail when a trunk commit past the grace window has no ferriskit/review status.
#[command("review:audit")]
pub async fn review_audit(
    /// The commit to audit; origin/<trunk> by default.
    commit: Option<String>,
    /// Minutes before a missing review counts, since a local one may still be running.
    #[arg(long, default_value_t = GRACE_MINUTES)]
    grace: i64,
    workflow: Section<Workflow>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let commit = commit.unwrap_or_else(|| format!("origin/{}", workflow.trunk));
    let audit = async {
        let repository = ready_github().await?;
        audit(&repository, &commit, grace).await
    };

    match audit.await {
        Ok(Audit::Reviewed(sha)) => console.success(format!("{} was reviewed.", short(&sha))),
        Ok(Audit::WithinGrace(sha)) => {
            console.info(format!(
                "{} is younger than {grace} minutes, so it was not audited.",
                short(&sha)
            ));
        }
        Ok(Audit::Unreviewed { sha, minutes }) => {
            console.error(unreviewed(&sha, minutes));
            return Ok(1);
        }
        Err(error) => {
            console.error(error.to_string());
            return Ok(1);
        }
    }

    Ok(0)
}

pub enum Audit {
    Reviewed(String),
    WithinGrace(String),
    Unreviewed { sha: String, minutes: i64 },
}

pub async fn audit(repository: &str, commit: &str, grace: i64) -> laravel::Result<Audit> {
    let sha = git(
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
        &format!("finding {commit}"),
    )
    .await?;
    let committed = git(&["show", "-s", "--format=%ct", &sha], "reading the commit's date").await?;
    let minutes = seconds_since(committed.parse()?) / 60;
    if minutes < grace {
        return Ok(Audit::WithinGrace(sha));
    }

    let endpoint = format!("repos/{repository}/commits/{sha}/statuses");
    let contexts = gh(
        &["api", "--paginate", &endpoint, "--jq", ".[].context"],
        "reading the commit's statuses",
    )
    .await?;

    Ok(if contexts.lines().any(|context| context == STATUS) {
        Audit::Reviewed(sha)
    } else {
        Audit::Unreviewed { sha, minutes }
    })
}

pub fn unreviewed(sha: &str, minutes: i64) -> String {
    format!(
        "{} is {minutes} minutes old and has no {STATUS} status. Review it: laravel review <from>..{sha} --publish",
        short(sha)
    )
}
