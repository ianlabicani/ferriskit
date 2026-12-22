use laravel::process::{self, ProcessFake};
use laravel::testing::prelude::*;

use crate::support::fake;

const TABLE: &str = "| Rule | Check |\n| A rule | `a_rule` in `tests/one.rs` |\n";
const TESTS: &str = "#[test]\nfn a_rule() {}\n#[test]\nfn another() {}\n";

fn change(after: &str, message: &str) -> ProcessFake {
    fake()
        .with("git show a:.ai/rules/enforcement.md", TABLE)
        .with("git ls-tree *", "src/app.rs\ntests/one.rs\n")
        .with("git diff --find-renames *", "")
        .with("git show a:tests/one.rs", TESTS)
        .with("git show b:tests/one.rs", after)
        .with("git log '--format=%B' *", message)
}

#[laravel::test]
async fn it_refuses_a_thinned_check(app: Application) {
    let _processes = change("#[test]\nfn a_rule() {}\n", "Tidy up\n");

    app.command("check:weakened a..b")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("tests/one.rs has 1 tests, down from 2, without saying why.");
}

#[laravel::test]
async fn it_allows_a_weakened_check_that_a_trailer_explains(app: Application) {
    let _processes = change(
        "#[test]\nfn a_rule() {}\n",
        "Tidy up\n\nWeakens-check: one the other rule is gone\n",
    );

    app.command("check:weakened a..b")
        .await
        .assert_successful()
        .assert_error_output_contains("Reason: the other rule is gone");
}

#[laravel::test]
async fn it_follows_a_moved_check(app: Application) {
    let _processes = fake()
        .with("git diff --find-renames *", "R100\ttests/one.rs\ttests/two.rs\n")
        .with("git show b:tests/two.rs", TESTS)
        .with("git show a:.ai/rules/enforcement.md", TABLE)
        .with("git ls-tree *", "tests/one.rs\n")
        .with("git show a:tests/one.rs", TESTS);

    app.command("check:weakened a..b").await.assert_successful();
}

#[laravel::test]
async fn it_protects_nothing_before_the_enforcement_table_exists(app: Application) {
    let _processes = fake()
        .with("git show *", process::result().exit_code(128))
        .with("git rev-parse --verify *", "a");

    app.command("check:weakened a..b").await.assert_successful();
}

#[laravel::test]
async fn it_refuses_a_three_dot_range(app: Application) {
    let _processes = fake();

    app.command("check:weakened a...b")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("<from>..<to>");
}
