use laravel::process::{self, ProcessFake};
use laravel::testing::prelude::*;

use crate::support::{MatchingAssertions, fake, with_commits, with_github};

const PROTECTED: &str = r#"[{"type":"deletion"},{"type":"non_fast_forward"}]"#;

/// GitHub is set up, unless a test's own fakes say otherwise first.
fn set_up(processes: ProcessFake) -> ProcessFake {
    with_commits(with_github(
        processes
            .with("gh api repos/acme/shop --jq *", "main\n")
            .with("gh api repos/acme/shop/branches/main *", "")
            .with("gh api repos/acme/shop/rules/branches/main", PROTECTED)
            .with("gh api repos/acme/shop/labels/review *", "")
            .with("gh issue list *", "[]")
            .with("git show -s *", "1700000000\n")
            .with("gh api --paginate *", "ferriskit/review\n")
            .with("gh secret list *", "LARAVEL_CLOUD_DEPLOY_HOOK\n"),
    ))
}

#[laravel::test]
async fn it_passes_when_everything_is_set_up(app: Application) {
    let _processes = set_up(fake());

    app.command("doctor")
        .await
        .assert_successful()
        .assert_error_output_contains("The workflow is set up.");
}

#[laravel::test]
async fn it_reports_without_changing_anything(app: Application) {
    let processes = set_up(
        fake()
            .with("gh api repos/acme/shop/rules/branches/main", "[]")
            .with("gh api repos/acme/shop/rulesets", "[]"),
    );

    app.command("doctor")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("does not fully protect the trunk main");

    processes.assert_none_ran_matching("gh api * --method*");
}

#[laravel::test]
async fn it_sets_up_the_ruleset_and_the_label_when_forced(app: Application) {
    let processes = set_up(
        fake()
            .with("gh api * '--method=POST' *", "")
            .with("gh api repos/acme/shop/rules/branches/main", "[]")
            .with("gh api repos/acme/shop/rulesets", "[]")
            .with(
                "gh api repos/acme/shop/labels/review *",
                process::result().error_output("HTTP 404").exit_code(1),
            ),
    );

    app.command("doctor --fix --force").await.assert_successful();

    processes
        .assert_ran_matching("gh api repos/acme/shop/rulesets '--method=POST' *")
        .assert_ran_matching("gh api repos/acme/shop/labels '--method=POST' *");
}

#[laravel::test]
async fn it_warns_about_an_unreviewed_trunk_and_an_old_review_issue(app: Application) {
    let _processes = set_up(
        fake()
            .with(
                "gh issue list *",
                r#"[{"number":9,"createdAt":"2025-01-01T00:00:00Z"}]"#,
            )
            .with("gh api --paginate *", ""),
    );

    app.command("doctor")
        .await
        .assert_successful()
        .assert_error_output_contains("Review issue #9 has been open")
        .assert_error_output_contains("has no ferriskit/review status");
}
