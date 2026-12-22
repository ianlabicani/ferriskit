use std::io::ErrorKind;

use laravel::process;
use laravel::testing::prelude::*;

const CLIPPY_ERROR: &str = r#"{"reason":"compiler-message","message":{"level":"error","message":"unused variable: `x`","spans":[{"file_name":"src/app.rs","line_start":7,"is_primary":true}]}}"#;

#[laravel::test]
async fn it_runs_every_tool_and_passes(app: Application) {
    let processes = process::fake();

    app.command("check")
        .await
        .assert_successful()
        .assert_output_contains(r#"{"tool":"fmt","result":"passed"}"#)
        .assert_output_contains(r#"{"tool":"check","result":"passed","failed":[]}"#);

    processes.assert_ran_in_order([
        "cargo nextest --version",
        "cargo fmt --check",
        "cargo clippy --all-targets '--message-format=json' -- -D warnings",
        "cargo nextest run --no-fail-fast",
        "npm run types:check",
        "npm run check",
        "npm test",
    ]);
}

#[laravel::test]
async fn it_summarizes_clippy_errors_and_fails(app: Application) {
    let _processes = process::fake().with(
        "cargo clippy *",
        process::result()
            .output(format!("{CLIPPY_ERROR}\n{CLIPPY_ERROR}\n"))
            .exit_code(101),
    );

    app.command("check")
        .await
        .assert_exit_code(1)
        .assert_output_contains(r#""errors":1,"failures":["src/app.rs:7: unused variable: `x`"]"#)
        .assert_output_contains(r#"{"tool":"check","result":"failed","failed":["clippy"]}"#);
}

#[laravel::test]
async fn it_lists_failing_tests(app: Application) {
    let _processes = process::fake().with(
        "cargo nextest run *",
        process::result()
            .error_output("        FAIL [   0.086s] (2/2) ferriskit::model_hooks a_test\n")
            .exit_code(100),
    );

    app.command("check")
        .await
        .assert_failed()
        .assert_output_contains(r#""failures":["ferriskit::model_hooks a_test"]"#);
}

#[laravel::test]
async fn it_falls_back_to_cargo_test_without_nextest(app: Application) {
    let processes = process::fake().with(
        "cargo nextest --version",
        process::result().failed_to_start(ErrorKind::NotFound),
    );

    app.command("check").await.assert_successful();

    processes
        .assert_ran("cargo test --no-fail-fast")
        .assert_not_ran("cargo nextest run --no-fail-fast");
}

#[laravel::test]
async fn it_attaches_the_panic_message_to_a_failing_test(app: Application) {
    let _processes = process::fake().with(
        "cargo nextest run *",
        process::result()
            .error_output(
                "        FAIL [   0.1s] (1/1) ferriskit::architecture actions_and_queries\n\
                 thread 'actions_and_queries' (1) panicked at tests/architecture/main.rs:12:5:\n\
                 src/features/demo/actions.rs (CreateDemoAction): one public method\n    \
                 fix: keep one handle\n\
                 test actions_and_queries ... FAILED\n\
                 note: run with `RUST_BACKTRACE=1`\n",
            )
            .exit_code(100),
    );

    app.command("check").await.assert_failed().assert_output_contains(
        r#""errors":1,"failures":["ferriskit::architecture actions_and_queries: src/features/demo/actions.rs (CreateDemoAction): one public method | fix: keep one handle | test actions_and_queries ... FAILED"]"#,
    );
}

#[laravel::test]
async fn it_lists_failing_frontend_tests(app: Application) {
    let _processes = process::fake().with(
        "npm test",
        process::result()
            .output(
                "✖ it fills required parameters (0.5ms)\n\
                 ✖ failing tests:\n\
                 ✖ it fills required parameters (0.5ms)\n",
            )
            .exit_code(1),
    );

    app.command("check").await.assert_failed().assert_output_contains(
        r#"{"tool":"frontend-tests","result":"failed","errors":1,"failures":["it fills required parameters"]}"#,
    );
}
