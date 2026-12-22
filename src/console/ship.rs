use laravel::Error;
use laravel::config::Section;
use laravel::console::{Console, command};

use super::check::every_check_passes;
use super::git::{git, git_agrees, ready_github, run, seconds_since, short};
use super::review::{Target, run_review};
use super::ship_lock::ShipLock;
use super::{reviewers, weakened};
use crate::config::workflow::{Review, Workflow};

/// Left out of the batch size: lock files, and code generated from other files.
const GENERATED: [&str; 4] = [
    "Cargo.lock",
    "package-lock.json",
    "resources/js/types/generated.ts",
    "resources/js/routes/",
];

/// Schema calls that break the code still running while a deploy replaces it.
const DESTRUCTIVE: [&str; 7] = [
    ".drop(",
    ".drop_column(",
    ".drop_constrained_foreign_id(",
    ".drop_if_exists(",
    ".rename(",
    ".rename_column(",
    ".change(",
];

/// Rebase onto the trunk, run every check, push, and review what was pushed.
#[command("ship")]
pub async fn ship(
    /// When to review: now, ci (GitHub Actions), or later; SHIP_REVIEW by default.
    #[arg(long, value_parser = ["now", "ci", "later"])]
    review: Option<String>,
    /// Push this topic branch and open or update its pull request, instead of pushing to the trunk.
    #[arg(long)]
    pr: bool,
    workflow: Section<Workflow>,
    settings: Section<Review>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let shipment = Shipment {
        trunk: &workflow.trunk,
        review: review.as_deref().unwrap_or(&workflow.ship_review),
        pull_request: pr || workflow.require_approval,
        workflow: &workflow,
        settings: &settings,
    };

    match shipment.ship(console).await {
        Ok(()) => Ok(0),
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}

struct Shipment<'a> {
    trunk: &'a str,
    review: &'a str,
    pull_request: bool,
    workflow: &'a Workflow,
    settings: &'a Review,
}

impl Shipment<'_> {
    async fn ship(&self, console: &mut Console) -> laravel::Result<()> {
        if !["now", "ci", "later"].contains(&self.review) {
            return Err(Error::msg(format!(
                "SHIP_REVIEW is now, ci, or later; got \"{}\".",
                self.review
            )));
        }
        let mut branch = self.ready_branch().await?;
        self.ensure_github_and_reviewer().await?;

        // Until the push. A pull request pushes a branch of its own, so it has nobody to wait for.
        let turn = if self.pull_request {
            None
        } else {
            Some(ShipLock::acquire(console).await?)
        };
        if turn.as_ref().is_some_and(|turn| turn.waited) {
            branch = self.ready_branch().await?;
        }

        self.rebase().await?;
        if self.unshipped().await? == 0 {
            console.info(format!("Nothing to ship: origin/{} has every commit.", self.trunk));
            return Ok(());
        }
        self.warn_about_the_batch(console).await?;
        self.check(console).await?;

        if self.pull_request {
            return self.open_pull_request(&branch, console).await;
        }

        let base = self.push_to_trunk(console).await?;
        drop(turn);
        let end = git(&["rev-parse", "HEAD"], "reading the pushed commit").await?;
        console.success(format!(
            "Pushed {}..{} to {}. CI runs on it now.",
            short(&base),
            short(&end),
            self.trunk
        ));
        if branch != self.trunk {
            self.catch_up_trunk(&branch, console).await?;
        }

        self.review_push(&base, &end, console).await;
        console.info("Now show the user what this delivered: \"Show the output\" in .ai/rules/branches.md.");
        Ok(())
    }

    /// The branch to ship, once nothing is left uncommitted.
    async fn ready_branch(&self) -> laravel::Result<String> {
        let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"], "reading the branch").await?;
        if branch == "HEAD" {
            return Err(Error::msg(
                "HEAD is detached. Check out the trunk, or a branch, and commit there.",
            ));
        }
        if self.pull_request && branch == self.trunk {
            return Err(Error::msg(format!(
                "A pull request needs a topic branch, not {branch}: git switch -c <name>, then ship again."
            )));
        }
        let changes = git(
            &["status", "--porcelain", "--untracked-files=no"],
            "reading the working tree",
        )
        .await?;
        if !changes.is_empty() {
            return Err(Error::msg(
                "The working tree has uncommitted changes, and only commits are shipped. Commit or stash them first.",
            ));
        }

        Ok(branch)
    }

    /// A push whose review cannot run would leave the change unreviewed, so look first.
    async fn ensure_github_and_reviewer(&self) -> laravel::Result<()> {
        if self.review == "later" && !self.pull_request {
            return Ok(());
        }
        let ready = async {
            ready_github().await?;
            if self.review == "now" {
                reviewers::available(self.settings).await?;
            }
            laravel::Result::Ok(())
        };

        ready.await.map_err(|error: Error| {
            Error::msg(format!(
                "{error} Nothing was checked or pushed. Set the project up with `laravel doctor --fix`, or ship with \
                 --review=later and review afterwards."
            ))
        })
    }

    async fn rebase(&self) -> laravel::Result<()> {
        let trunk = self.trunk;
        git(
            &["fetch", "--quiet", "origin", trunk],
            &format!("fetching origin/{trunk}"),
        )
        .await?;
        if git_agrees(&["rebase", "--quiet", &format!("origin/{trunk}")]).await? {
            return Ok(());
        }

        run(&["git", "rebase", "--abort"]).await?;
        Err(Error::msg(format!(
            "Your commits conflict with origin/{trunk}, so nothing was shipped and the rebase was undone. Run `git \
             pull --rebase origin {trunk}`, resolve the conflicts, and ship again."
        )))
    }

    async fn unshipped(&self) -> laravel::Result<u64> {
        let count = git(&["rev-list", "--count", &self.range()], "counting the commits").await?;

        Ok(count.parse()?)
    }

    fn range(&self) -> String {
        format!("origin/{}..HEAD", self.trunk)
    }

    async fn warn_about_the_batch(&self, console: &mut Console) -> laravel::Result<()> {
        let limit = self.workflow.batch_lines;
        let changes = git(&["diff", "--numstat", &self.range()], "measuring the batch").await?;
        let lines = changed_lines(&changes);
        if limit > 0 && lines > limit {
            console.warn(format!(
                "This batch changes {lines} lines, more than SHIP_BATCH_LINES ({limit}). Ship each working step on its \
                 own next time."
            ));
        }

        let limit = self.workflow.max_age_hours;
        let dates = git(&["log", "--format=%at", &self.range()], "reading the commit dates").await?;
        let oldest = dates.lines().filter_map(|date| date.parse().ok()).min();
        let hours = oldest.map_or(0, |oldest| seconds_since(oldest) / 3600);
        if limit > 0 && hours >= limit {
            console.warn(format!(
                "The oldest commit here is {hours} hours old, past SHIP_MAX_AGE_HOURS ({limit}). Ship at least daily: \
                 switch unfinished work off with a flag (.ai/rules/flags.md)."
            ));
        }

        let migrations = git(
            &[
                "diff",
                "--name-only",
                "--diff-filter=AM",
                &self.range(),
                "--",
                "database/migrations",
            ],
            "listing the migrations",
        )
        .await?;
        for path in migrations.lines() {
            let source = git(&["show", &format!("HEAD:{path}")], &format!("reading {path}")).await?;
            if DESTRUCTIVE.iter().any(|call| source.contains(call)) {
                console.warn(format!(
                    "{path} drops, renames, or changes a column or table. The code still running during a deploy must \
                     work with the new schema: expand first, and drop a column only after nothing uses it."
                ));
            }
        }

        Ok(())
    }

    async fn check(&self, console: &mut Console) -> laravel::Result<()> {
        console.info("Running every check.");
        if !every_check_passes(console).await {
            return Err(Error::msg(
                "A check failed, so nothing was pushed. Fix it, commit, and ship again.",
            ));
        }
        if !weakened::refuse_unexplained(&self.range(), console).await? {
            return Err(Error::msg("These commits weaken a check, so nothing was pushed."));
        }

        Ok(())
    }

    /// Pushes, once more when the trunk moved while the checks ran, and returns where the trunk was.
    async fn push_to_trunk(&self, console: &mut Console) -> laravel::Result<String> {
        let trunk = self.trunk;
        for attempt in 1..=2 {
            let origin = format!("origin/{trunk}");
            let base = git(&["rev-parse", &origin], &format!("reading {origin}")).await?;
            let push = run(&["git", "push", "--quiet", "origin", &format!("HEAD:{trunk}")]).await?;
            if push.successful() {
                return Ok(base);
            }

            let error = push.error_output();
            if !["fetch first", "non-fast-forward"]
                .iter()
                .any(|moved| error.contains(moved))
            {
                return Err(Error::msg(format!("The push to {trunk} failed: {}", error.trim())));
            }
            if attempt == 1 {
                console.warn(format!(
                    "Someone pushed to {trunk} first. Rebasing onto it and checking again."
                ));
                self.rebase().await?;
                self.check(console).await?;
            }
        }

        Err(Error::msg(format!("{trunk} moved again while checking. Ship again.")))
    }

    /// Moves the local trunk up to what was pushed, when that only fast-forwards it.
    async fn catch_up_trunk(&self, branch: &str, console: &mut Console) -> laravel::Result<()> {
        let trunk = self.trunk;
        let moved = git_agrees(&["merge-base", "--is-ancestor", trunk, "HEAD"]).await?
            && git_agrees(&["branch", "-f", trunk, "HEAD"]).await?;
        console.info(if moved {
            format!("Moved {trunk} up to it. {branch} is fully shipped: delete it, or keep committing on it.")
        } else {
            format!("{branch} is fully shipped. Run `git pull --rebase origin {trunk}` on your local {trunk}.")
        });

        Ok(())
    }

    /// Feedback, not a gate: a review that fails leaves the push standing.
    async fn review_push(&self, base: &str, end: &str, console: &mut Console) {
        let command = format!("laravel review {}..{} --publish", short(base), short(end));
        match self.review {
            "ci" => console.info("GitHub Actions reviews it and publishes the findings."),
            "later" => console.info(format!("Review it when you are ready: {command}")),
            _ => {
                let target = Target::Range(format!("{base}..{end}"));
                if let Err(error) = run_review(target, None, true, self.settings, console).await {
                    console.warn(format!(
                        "{error} The push stands, but its review did not finish. Run it again: {command}"
                    ));
                }
            }
        }
    }

    async fn open_pull_request(&self, branch: &str, console: &mut Console) -> laravel::Result<()> {
        let repository = ready_github().await?;
        git(
            &["push", "--quiet", "--force-with-lease", "-u", "origin", branch],
            &format!("pushing {branch}"),
        )
        .await?;

        let find = [
            "gh",
            "pr",
            "list",
            "--repo",
            &repository,
            "--head",
            branch,
            "--state",
            "open",
            "--json",
            "url",
            "--jq",
            ".[0].url // empty",
        ];
        let mut url = run(&find).await?.output().trim().to_string();
        if url.is_empty() {
            url = super::git::gh(
                &[
                    "pr",
                    "create",
                    "--repo",
                    &repository,
                    "--base",
                    self.trunk,
                    "--head",
                    branch,
                    "--fill",
                ],
                "opening the pull request",
            )
            .await?;
        }
        console.success(format!("Pushed {branch}. Pull request: {url}"));

        let number = url.rsplit('/').next().and_then(|number| number.parse().ok());
        let Some(number) = number else {
            return Err(Error::msg(format!(
                "The pull request's number could not be read from {url}."
            )));
        };
        let command = format!("laravel review --pr={number} --publish");
        match self.review {
            "ci" => console.info("GitHub Actions reviews it and comments the findings."),
            "later" => console.info(format!("Review it when you are ready: {command}")),
            _ => {
                if let Err(error) = run_review(Target::PullRequest(number), None, true, self.settings, console).await {
                    console.warn(format!("{error} The pull request stands. Review it again: {command}"));
                }
            }
        }

        Ok(())
    }
}

/// Added and removed lines in `git diff --numstat`, generated files aside.
fn changed_lines(numstat: &str) -> u64 {
    numstat
        .lines()
        .filter_map(|line| {
            let mut columns = line.splitn(3, '\t');
            let (added, removed, path) = (columns.next()?, columns.next()?, columns.next()?);
            // A binary file has "-" for its counts.
            let lines = added.parse::<u64>().unwrap_or(0) + removed.parse::<u64>().unwrap_or(0);
            (!GENERATED.iter().any(|generated| path.starts_with(generated))).then_some(lines)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::changed_lines;

    #[test]
    fn the_batch_leaves_out_generated_and_binary_files() {
        let numstat = "10\t5\tsrc/app.rs\n900\t0\tCargo.lock\n40\t2\tresources/js/routes/roles.ts\n-\t-\tlogo.png";

        assert_eq!(changed_lines(numstat), 15);
    }
}
