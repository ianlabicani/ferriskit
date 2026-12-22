use std::fs::File;
use std::time::{Duration, SystemTime};

use laravel::process;
use laravel::testing::prelude::*;

use crate::support::{BASE, END, FIX_FIRST, MatchingAssertions, NOTE, claude, codex, fake, with_commits, with_github};

#[laravel::test]
async fn it_reviews_both_axes_and_files_the_findings(app: Application) {
    let processes = with_commits(with_github(
        fake()
            .with(
                "gh issue view 41 *",
                r#"{"title":"Roles","body":"Add roles.","comments":[]}"#,
            )
            .with(
                "codex exec *",
                process::sequence([codex(FIX_FIRST, "Standards."), codex(NOTE, "Spec.")]),
            )
            .with("git merge-base --is-ancestor *", "")
            .with("gh api repos/acme/shop/commits/* *", "dana\n")
            .with("gh issue create *", "https://github.com/acme/shop/issues/9\n")
            .with("gh api repos/acme/shop/statuses/* *", ""),
    ));

    app.command("review a..b --publish")
        .await
        .assert_successful()
        .assert_output_contains("## Standards")
        .assert_output_contains("## Spec")
        .assert_error_output_contains("1 fix-first, 1 note")
        .assert_error_output_contains("https://github.com/acme/shop/issues/9");

    processes
        .assert_times_matching("codex exec *", 2)
        .assert_ran_matching("gh issue create * --label review * --assignee dana")
        .assert_ran_matching("gh api repos/acme/shop/statuses/* 'state=failure' *");
}

#[laravel::test]
async fn it_marks_a_clean_review_without_filing_an_issue(app: Application) {
    let processes = with_commits(with_github(
        fake()
            .with("gh issue view 41 *", process::result().exit_code(1))
            .with("codex exec *", codex("", "Nothing."))
            .with("git merge-base --is-ancestor *", "")
            .with("gh api repos/acme/shop/statuses/* *", ""),
    ));

    app.command("review a..b --publish")
        .await
        .assert_successful()
        .assert_error_output_contains("Spec issue #41 could not be read");

    processes
        .assert_none_ran_matching("gh issue create *")
        .assert_ran_matching("gh api * 'state=success' * '*spec #41 unreadable*'");
}

#[laravel::test]
async fn it_falls_back_when_the_first_runner_fails(app: Application) {
    let processes = with_commits(with_github(
        fake()
            .with("gh issue view 41 *", process::result().exit_code(1))
            .with(
                "codex exec *",
                process::result().error_output("ERROR: usage limit").exit_code(1),
            )
            .with("claude -p *", claude("", "Nothing."))
            .with("git merge-base --is-ancestor *", ""),
    ));

    app.command("review a..b")
        .await
        .assert_successful()
        .assert_error_output_contains("Codex: the Standards reviewer gave no result: ERROR: usage limit");

    processes
        .assert_times_matching("claude -p *", 2)
        .assert_none_ran_matching("gh api *");
}

#[laravel::test]
async fn it_refuses_a_range_that_runs_backwards(app: Application) {
    let _processes = with_commits(with_github(
        fake().with("git merge-base --is-ancestor *", process::result().exit_code(1)),
    ));

    app.command("review a..b")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("a is not an ancestor of b");
}

#[laravel::test]
async fn it_comments_on_a_pull_request(app: Application) {
    let view = format!(r#"{{"baseRefOid":"{BASE}","headRefOid":"{END}"}}"#);
    let processes = with_commits(with_github(
        fake()
            .with("gh pr view 7 *", view)
            .with("git cat-file *", "")
            .with("git merge-base *", BASE)
            .with("gh issue view 41 *", process::result().exit_code(1))
            .with("codex exec *", codex(FIX_FIRST, "Report."))
            .with("gh pr comment 7 *", "https://github.com/acme/shop/pull/7#c1\n")
            .with("gh api repos/acme/shop/statuses/* *", ""),
    ));

    app.command("review --pr=7 --publish").await.assert_successful();

    processes
        .assert_ran_matching("gh pr comment 7 *")
        .assert_none_ran_matching("gh issue create *");
}

#[laravel::test]
async fn the_audit_fails_an_old_commit_without_a_review(app: Application) {
    let _processes = with_commits(with_github(
        fake()
            .with("git show -s *", "1700000000\n")
            .with("gh api --paginate *", "ci\n"),
    ));

    app.command("review:audit")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("has no ferriskit/review status");
}

#[laravel::test]
async fn the_audit_passes_a_reviewed_commit_and_waits_for_a_fresh_one(app: Application) {
    let processes = with_commits(with_github(
        fake()
            .with(
                "git show -s *",
                process::sequence([
                    "1700000000".to_string(),
                    laravel::now().timestamp().as_second().to_string(),
                ]),
            )
            .with("gh api --paginate *", "ci\nferriskit/review\n"),
    ));

    app.command("review:audit").await.assert_successful();
    app.command("review:audit").await.assert_successful();

    processes.assert_times_matching("gh api --paginate *", 1);
}

#[laravel::test]
async fn it_clears_what_a_killed_review_left_and_no_running_ones(app: Application) {
    let folder = |name: &str| {
        let folder = laravel::config()
            .app
            .base_path
            .join(format!("storage/framework/review/{name}-{}", laravel::str::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    };
    let (running, killed) = (folder("running"), folder("killed"));
    let two_days_ago = SystemTime::now() - Duration::from_secs(2 * 24 * 60 * 60);
    File::open(&killed).unwrap().set_modified(two_days_ago).unwrap();
    let _processes = with_commits(with_github(
        fake()
            .with("gh issue view 41 *", process::result().exit_code(1))
            .with("codex exec *", codex("", "Nothing."))
            .with("git merge-base --is-ancestor *", ""),
    ));

    app.command("review a..b").await.assert_successful();

    let (kept, cleared) = (running.exists(), !killed.exists());
    std::fs::remove_dir_all(&running).unwrap();
    assert!(kept && cleared, "kept: {kept}, cleared: {cleared}");
}
