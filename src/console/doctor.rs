use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::process::Process;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use super::git::{gh, git, ready_github, run, seconds_since};
use super::review::LABEL;
use super::review_audit::{Audit, GRACE_MINUTES, audit, unreviewed};
use super::reviewers;
use crate::config::flags::Flags;
use crate::config::workflow::{Review, Workflow};

/// The checks a pull request must pass when approval is required: the jobs of `.github/workflows/ci.yml`.
const REQUIRED_CHECKS: [&str; 3] = ["Rust", "Frontend", "Flags on"];
/// The repository secret the `deploy` job in `.github/workflows/ci.yml` calls.
const DEPLOY_HOOK: &str = "LARAVEL_CLOUD_DEPLOY_HOOK";
const FLAGS: &str = "src/flags.rs";

/// Check, and with --fix set up, the GitHub settings and tools the workflow relies on.
#[command("doctor")]
pub async fn doctor(
    /// Set up what is missing, after confirmation.
    #[arg(long)]
    fix: bool,
    /// With --fix, change GitHub settings without asking.
    #[arg(long, requires = "fix")]
    force: bool,
    workflow: Section<Workflow>,
    settings: Section<Review>,
    flags: Section<Flags>,
    console: &mut Console,
) -> laravel::Result<u8> {
    warn_about_stale_flags(flags.stale_days, console).await?;
    let problems = diagnose(&workflow, &settings, console).await?;
    if problems.is_empty() {
        console.success("The workflow is set up.");
        return Ok(0);
    }
    for problem in &problems {
        console.error(&problem.message);
    }

    let fixes: Vec<&Fix> = problems.iter().filter_map(|problem| problem.fix.as_ref()).collect();
    if fixes.is_empty() {
        return Ok(1);
    }
    if !fix {
        console.info("Set up what can be with `laravel doctor --fix`.");
        return Ok(1);
    }

    console.warn("--fix changes these settings on GitHub:");
    for fix in &fixes {
        console.line(format!("- {}", fix.description));
    }
    if !force && !console.confirm("Make these changes?").default(false).await? {
        console.info("Nothing was changed. Without a terminal, pass --force.");
        return Ok(1);
    }

    let mut unfixed = problems.len() - fixes.len();
    for fix in fixes {
        match fix.apply().await? {
            None => console.success(&fix.description),
            Some(error) => {
                unfixed += 1;
                console.error(format!("Could not: {}. {error}", fix.description));
            }
        }
    }

    Ok(u8::from(unfixed > 0))
}

struct Problem {
    message: String,
    fix: Option<Fix>,
}

/// One `gh api` call that sets something up.
struct Fix {
    description: String,
    arguments: Vec<String>,
    body: Value,
}

impl Fix {
    /// Why GitHub refused, or nothing when it worked.
    async fn apply(&self) -> laravel::Result<Option<String>> {
        let command = ["gh", "api"]
            .map(String::from)
            .into_iter()
            .chain(self.arguments.clone());
        let result = Process::new(command.chain(["--input", "-", "--silent"].map(String::from)))
            .input(self.body.to_string())
            .run()
            .await?;

        Ok(result.failed().then(|| result.error_output().trim().to_string()))
    }
}

async fn diagnose(workflow: &Workflow, settings: &Review, console: &mut Console) -> laravel::Result<Vec<Problem>> {
    let mut problems = Vec::new();
    if workflow.ship_review == "now"
        && let Err(error) = reviewers::available(settings).await
    {
        problems.push(Problem {
            message: error.to_string(),
            fix: None,
        });
    }

    match ready_github().await {
        Ok(repository) => problems.extend(github_problems(&repository, workflow, settings, console).await?),
        Err(error) => problems.push(Problem {
            message: format!("{error} `laravel ship` publishes its review there."),
            fix: None,
        }),
    }

    Ok(problems)
}

async fn github_problems(
    repository: &str,
    workflow: &Workflow,
    settings: &Review,
    console: &mut Console,
) -> laravel::Result<Vec<Problem>> {
    let trunk = &workflow.trunk;
    let default_branch = run(&["gh", "api", &format!("repos/{repository}"), "--jq", ".default_branch"]).await?;
    if default_branch.failed() {
        console.warn(format!(
            "Could not reach GitHub for {repository}, so its settings were not checked."
        ));
        return Ok(Vec::new());
    }
    let mut problems = Vec::new();

    if !exists(&format!("repos/{repository}/branches/{trunk}")).await? {
        problems.push(Problem {
            message: format!("The trunk {trunk} is not on {repository}. Push it, or set WORKFLOW_TRUNK."),
            fix: None,
        });
    } else {
        let default_branch = default_branch.output().trim().to_string();
        if default_branch != *trunk {
            problems.push(Problem {
                message: format!("GitHub's default branch is {default_branch}, not the trunk {trunk}."),
                fix: Some(Fix {
                    description: format!("Make {trunk} the default branch"),
                    arguments: vec![format!("repos/{repository}"), "--method=PATCH".into()],
                    body: json!({ "default_branch": trunk }),
                }),
            });
        }
        problems.extend(trunk_protection(repository, workflow, console).await?);
    }

    if !exists(&format!("repos/{repository}/labels/{LABEL}")).await? {
        problems.push(Problem {
            message: format!("The {LABEL} label is missing, so `laravel ship` cannot file review findings."),
            fix: Some(Fix {
                description: format!("Create the {LABEL} label"),
                arguments: vec![format!("repos/{repository}/labels"), "--method=POST".into()],
                body: json!({
                    "name": LABEL,
                    "color": "d93f0b",
                    "description": "Findings from laravel review, fixed in the next increment",
                }),
            }),
        });
    }

    warn_about_stale_review_issues(repository, workflow, console).await?;
    if let Ok(Audit::Unreviewed { sha, minutes }) = audit(repository, &format!("origin/{trunk}"), GRACE_MINUTES).await {
        console.warn(unreviewed(&sha, minutes));
    }
    problems.extend(secret_problems(repository, workflow, settings, console).await?);

    Ok(problems)
}

/// Whether GitHub has something. Only a 404 means no: any other failure is left for the next run.
async fn exists(endpoint: &str) -> laravel::Result<bool> {
    let result = run(&["gh", "api", endpoint, "--silent"]).await?;

    Ok(result.successful() || !result.error_output().contains("404"))
}

/// The trunk may be neither deleted nor force-pushed, and with approval required, only merged into.
async fn trunk_protection(
    repository: &str,
    workflow: &Workflow,
    console: &mut Console,
) -> laravel::Result<Option<Problem>> {
    let trunk = &workflow.trunk;
    let rules = run(&["gh", "api", &format!("repos/{repository}/rules/branches/{trunk}")]).await?;
    if rules.failed() {
        if rules.error_output().contains("Upgrade to GitHub") {
            let message = format!(
                "GitHub offers no rulesets for {repository} on its plan, so nothing stops deleting or force-pushing \
                 {trunk}."
            );
            if workflow.require_approval {
                let message = format!("{message} The approval WORKFLOW_REQUIRE_APPROVAL asks for is not enforced.");
                return Ok(Some(Problem { message, fix: None }));
            }
            console.warn(message);
        } else {
            console.warn(format!(
                "Could not read the rules for {trunk}, so they were not checked."
            ));
        }
        return Ok(None);
    }
    let rules: Value = serde_json::from_str(&rules.output()).unwrap_or_default();
    if protects(&rules, workflow) {
        return Ok(None);
    }

    let name = format!("{trunk} (trunk)");
    let list = format!("repos/{repository}/rulesets");
    let rulesets = gh(&["api", &list], "listing the rulesets").await?;
    let rulesets: Value = serde_json::from_str(&rulesets).unwrap_or_default();
    // GitHub refuses a second ruleset of the same name, so one that lacks a rule is replaced.
    let existing = rulesets
        .as_array()
        .into_iter()
        .flatten()
        .find(|ruleset| ruleset["name"] == name.as_str())
        .and_then(|ruleset| ruleset["id"].as_u64());
    let (endpoint, method) = match existing {
        Some(id) => (format!("{list}/{id}"), "--method=PUT"),
        None => (list, "--method=POST"),
    };
    let requires = if workflow.require_approval {
        ", and requires an approved pull request with passing checks"
    } else {
        ""
    };

    Ok(Some(Problem {
        message: format!("GitHub does not fully protect the trunk {trunk}."),
        fix: Some(Fix {
            description: format!("Set a \"{name}\" ruleset that blocks deleting and force-pushing it{requires}"),
            arguments: vec![endpoint, method.into()],
            body: json!({
                "name": name,
                "target": "branch",
                "enforcement": "active",
                "conditions": { "ref_name": { "include": [format!("refs/heads/{trunk}")], "exclude": [] } },
                "rules": trunk_rules(workflow),
            }),
        }),
    }))
}

fn trunk_rules(workflow: &Workflow) -> Vec<Value> {
    let mut rules = vec![json!({ "type": "deletion" }), json!({ "type": "non_fast_forward" })];
    if workflow.require_approval {
        rules.push(json!({
            "type": "pull_request",
            "parameters": {
                "required_approving_review_count": workflow.approvals.max(1),
                "dismiss_stale_reviews_on_push": true,
                "require_code_owner_review": false,
                "require_last_push_approval": false,
                "required_review_thread_resolution": false,
            },
        }));
        rules.push(json!({
            "type": "required_status_checks",
            "parameters": {
                "strict_required_status_checks_policy": false,
                "required_status_checks": REQUIRED_CHECKS.map(|check| json!({ "context": check })),
            },
        }));
    }

    rules
}

fn protects(rules: &Value, workflow: &Workflow) -> bool {
    let rule = |kind: &str| rules.as_array()?.iter().find(|rule| rule["type"] == kind);
    let blocks_rewriting = rule("deletion").is_some() && rule("non_fast_forward").is_some();
    if !workflow.require_approval {
        return blocks_rewriting;
    }

    let approvals = rule("pull_request")
        .and_then(|rule| rule["parameters"]["required_approving_review_count"].as_u64())
        .unwrap_or(0);
    let checks = rule("required_status_checks").map(|rule| &rule["parameters"]["required_status_checks"]);
    let checked = |name: &str| {
        checks
            .and_then(Value::as_array)
            .is_some_and(|checks| checks.iter().any(|check| check["context"] == name))
    };

    blocks_rewriting && approvals >= u64::from(workflow.approvals.max(1)) && REQUIRED_CHECKS.into_iter().all(checked)
}

/// Findings are fixed in the next increment, so an old issue means the loop stalled.
async fn warn_about_stale_review_issues(
    repository: &str,
    workflow: &Workflow,
    console: &mut Console,
) -> laravel::Result<()> {
    let limit = workflow.review_issue_days;
    if limit == 0 {
        return Ok(());
    }
    let command = [
        "gh",
        "issue",
        "list",
        "--repo",
        repository,
        "--label",
        LABEL,
        "--state",
        "open",
        "--json",
        "number,createdAt",
    ];
    let issues: Value = serde_json::from_str(&run(&command).await?.output()).unwrap_or_default();
    for issue in issues.as_array().into_iter().flatten() {
        let created = issue["createdAt"]
            .as_str()
            .and_then(|date| date.parse::<Timestamp>().ok());
        let days = created.map_or(0, |created| seconds_since(created.as_second()) / 86_400);
        if days >= limit {
            console.warn(format!(
                "Review issue #{} has been open for {days} days. Fix its findings before new work.",
                issue["number"]
            ));
        }
    }

    Ok(())
}

async fn secret_problems(
    repository: &str,
    workflow: &Workflow,
    settings: &Review,
    console: &mut Console,
) -> laravel::Result<Option<Problem>> {
    let list = [
        "gh", "secret", "list", "--repo", repository, "--json", "name", "--jq", ".[].name",
    ];
    let secrets = run(&list).await?;
    if secrets.failed() {
        return Ok(None);
    }
    let output = secrets.output();
    let names: Vec<&str> = output.lines().collect();
    if !names.contains(&DEPLOY_HOOK) {
        console.warn(format!(
            "The repository has no {DEPLOY_HOOK} secret, so CI deploys nothing. For Laravel Cloud, turn off push to \
             deploy and store the environment's deploy hook: gh secret set {DEPLOY_HOOK}"
        ));
    }
    if workflow.ship_review != "ci" {
        return Ok(None);
    }

    let needed = reviewers::configured(settings)?
        .into_iter()
        .map(reviewers::Reviewer::secret);
    let needed: Vec<&str> = needed.collect();
    Ok((!needed.iter().any(|secret| names.contains(secret))).then(|| Problem {
        message: format!(
            "SHIP_REVIEW is ci, but the repository has no {} secret to review with.",
            needed.join(" or ")
        ),
        fix: None,
    }))
}

/// A flag is for work in progress, so an old one is finished and due for removal, or held back.
async fn warn_about_stale_flags(limit: i64, console: &mut Console) -> laravel::Result<()> {
    let source = std::fs::read_to_string(laravel::config().app.base_path.join(FLAGS)).unwrap_or_default();
    if limit == 0 {
        return Ok(());
    }
    for name in flag_names(&source) {
        let search = format!("-Sfn {name}(");
        let dates = git(
            &["log", &search, "--format=%at", "--", FLAGS],
            &format!("dating the flag {name}"),
        )
        .await?;
        let added = dates.lines().filter_map(|date| date.parse().ok()).min();
        let days = added.map_or(0, |added| seconds_since(added) / 86_400);
        if days >= limit {
            console.warn(format!(
                "The flag {name} was added {days} days ago. Once it is on for everyone, remove it with its off path, \
                 then run laravel feature:purge with its name."
            ));
        }
    }

    Ok(())
}

/// The functions `#[flag]` marks, except the one FerrisKit keeps its own state in.
fn flag_names(source: &str) -> Vec<&str> {
    source
        .split("\n#[flag")
        .skip(1)
        .filter_map(|flag| flag.split_once("fn ")?.1.split_once('('))
        .map(|(name, _)| name)
        .filter(|name| *name != "released_flags")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::flag_names;

    #[test]
    fn flags_are_read_from_their_source() {
        let source = "use x;\n#[flag]\npub fn released_flags() -> Option<Vec<String>> {}\n\n/// New.\n#[flag(name = \"a\")]\npub async fn new_checkout(user: Option<&User>) {}\n";

        assert_eq!(flag_names(source), ["new_checkout"]);
    }
}
