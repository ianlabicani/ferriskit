use std::fs::File;
use std::io::Write;

use laravel::process::{self, Invocation, ProcessFake};
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::{MatchingAssertions, codex, fake, git_directory, with_commits, with_github};

/// Everything passes, unless a test's own fakes say otherwise first.
fn passing(processes: ProcessFake) -> ProcessFake {
    with_commits(with_github(
        processes
            .with("git status *", "")
            .with("git fetch *", "")
            .with("git rebase *", "")
            .with("git push *", "")
            .with("cargo *", "")
            .with("npm *", "")
            .with("git show *", process::result().exit_code(128))
            .with("git merge-base --is-ancestor *", "")
            .with("gh issue view *", process::result().exit_code(1))
            .with("codex exec *", codex("", "Nothing."))
            .with("gh api repos/acme/shop/statuses/* *", ""),
    ))
}

#[laravel::test]
async fn it_rebases_checks_pushes_and_reviews_in_that_order(app: Application) {
    let processes = passing(fake());

    app.command("ship")
        .await
        .assert_successful()
        .assert_error_output_contains("Pushed 1111111..2222222 to main")
        .assert_error_output_contains("show the user what this delivered");

    processes
        .assert_ran_matching("git rebase --quiet origin/main")
        .assert_ran_matching("cargo clippy *")
        .assert_times_matching("git push --quiet origin HEAD:main", 1)
        .assert_ran_matching("codex exec *")
        .assert_ran_matching("gh api * 'state=success' *");
}

#[laravel::test]
async fn a_red_check_pushes_nothing(app: Application) {
    let processes = passing(fake().with("cargo clippy *", process::result().exit_code(101)));

    app.command("ship")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("nothing was pushed");

    processes
        .assert_none_ran_matching("git push *")
        .assert_none_ran_matching("codex exec *");
}

#[laravel::test]
async fn it_refuses_uncommitted_changes(app: Application) {
    let processes = passing(fake().with("git status *", " M src/app.rs\n"));

    app.command("ship").await.assert_exit_code(1);

    processes.assert_none_ran_matching("git fetch *");
}

#[laravel::test]
async fn it_undoes_a_rebase_that_conflicts(app: Application) {
    let processes = passing(
        fake()
            .with("git rebase --abort", "")
            .with("git rebase *", process::result().exit_code(1)),
    );

    app.command("ship")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("conflict with origin/main");

    processes
        .assert_ran_matching("git rebase --abort")
        .assert_none_ran_matching("git push *");
}

#[laravel::test]
async fn it_checks_again_when_the_trunk_moved(app: Application) {
    let processes = passing(fake().with(
        "git push *",
        process::sequence([
            process::result().error_output("rejected (fetch first)").exit_code(1),
            process::result(),
        ]),
    ));

    app.command("ship --review=later").await.assert_successful();

    processes
        .assert_times_matching("git push *", 2)
        .assert_times_matching("cargo clippy *", 2)
        .assert_none_ran_matching("codex exec *");
}

#[laravel::test]
async fn it_refuses_before_checking_when_the_review_cannot_run(app: Application) {
    let processes = passing(fake().with("gh auth status", process::result().exit_code(1)));

    app.command("ship")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("gh is not signed in");

    processes
        .assert_none_ran_matching("cargo *")
        .assert_none_ran_matching("git push *");
}

#[laravel::test]
async fn it_warns_about_a_big_old_or_destructive_batch(app: Application) {
    let _processes = passing(
        fake()
            .with("git diff --numstat *", "900\t0\tsrc/app.rs\n")
            .with("git log '--format=%at' *", "1700000000\n")
            .with(
                "git diff --name-only *--diff-filter*",
                "database/migrations/drop_name.rs\n",
            )
            .with("git show HEAD:database/*", "table.drop_column(\"name\");"),
    );

    app.command("ship --review=later")
        .await
        .assert_successful()
        .assert_error_output_contains("changes 900 lines")
        .assert_error_output_contains("hours old")
        .assert_error_output_contains("drops, renames, or changes a column");
}

#[laravel::test]
async fn a_branch_ships_to_the_trunk_and_moves_the_local_one(app: Application) {
    let processes = passing(
        fake()
            .with("git rev-parse --abbrev-ref HEAD", "roles\n")
            .with("git branch -f main HEAD", ""),
    );

    app.command("ship --review=later").await.assert_successful();

    processes
        .assert_ran_matching("git push --quiet origin HEAD:main")
        .assert_ran_matching("git branch -f main HEAD");
}

#[laravel::test]
async fn a_pull_request_pushes_the_branch_and_never_the_trunk(app: Application) {
    let processes = passing(
        fake()
            .with("git rev-parse --abbrev-ref HEAD", "roles\n")
            .with("gh pr list *", "")
            .with("gh pr create *", "https://github.com/acme/shop/pull/7\n"),
    );

    app.command("ship --pr --review=later")
        .await
        .assert_successful()
        .assert_error_output_contains("laravel review --pr=7 --publish");

    processes
        .assert_ran_matching("git push --quiet --force-with-lease -u origin roles")
        .assert_none_ran_matching("git push * HEAD:main");
}

#[laravel::test]
async fn a_pull_request_needs_a_topic_branch(app: Application) {
    let _processes = passing(fake());

    app.command("ship --pr")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("needs a topic branch");
}

#[laravel::test]
async fn it_waits_while_another_worktree_is_shipping(app: Application) {
    let shared = git_directory();
    let mut lock = File::create_new(format!("{shared}/ferriskit-ship.lock")).unwrap();
    lock.write_all(b"/work/other").unwrap();
    lock.lock().unwrap();
    let processes = passing(fake().with("git rev-parse * --git-common-dir", shared));

    let (shipped, ()) = tokio::join!(app.command("ship --review=later"), async {
        task::sleep(200.milliseconds()).await;
        processes.assert_none_ran_matching("git fetch *");
        lock.unlock().unwrap();
    });

    shipped
        .assert_successful()
        .assert_error_output_contains("/work/other is shipping");
    // The checkout may have changed during the wait, so it is looked at again.
    processes
        .assert_times_matching("git status *", 2)
        .assert_times_matching("git push *", 1);
}

#[laravel::test]
async fn the_next_worktree_ships_while_this_one_is_reviewed(app: Application) {
    let shared = git_directory();
    let path = format!("{shared}/ferriskit-ship.lock");
    let _processes = passing(fake().with("git rev-parse * --git-common-dir", shared).with(
        "codex exec *",
        move |_: &Invocation| {
            File::open(&path).unwrap().try_lock().expect("the lock is free");
            process::result().output(codex("", "Nothing."))
        },
    ));

    app.command("ship").await.assert_successful();
}
