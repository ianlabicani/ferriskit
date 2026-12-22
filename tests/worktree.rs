//! The `worktree` command, with real git in a project of its own. Only npm and cargo are faked.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};

use app::testing::{environment, on_database};
use laravel::db;
use laravel::process::{self, FakeResult, Invocation, ProcessFake};
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;

/// A clone of a bare origin, side by side in a folder that goes with the test.
struct Project {
    sandbox: PathBuf,
}

impl Project {
    fn new() -> Self {
        let id = laravel::str::uuid();
        let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("worktree-{id}"));
        let project = Self { sandbox };
        fs::create_dir_all(project.root()).unwrap();
        for args in [
            "init -q -b main",
            "config user.email test@example.com",
            "config user.name Test",
            "config commit.gpgsign false",
            "init -q --bare ../origin.git",
            "remote add origin ../origin.git",
        ] {
            project.git(args);
        }
        fs::write(project.root().join(".gitignore"), ".env\n/.claude\n").unwrap();
        fs::write(
            project.root().join(".env.example"),
            "APP_KEY=\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\nSHIP_REVIEW=now\n",
        )
        .unwrap();
        fs::write(
            project.root().join(".env"),
            "APP_KEY=secret\nDATABASE_URL=postgres://postgres@127.0.0.1/ferriskit_shop\nSHIP_REVIEW=later\n",
        )
        .unwrap();
        for args in ["add .", "commit -qm start", "push -q origin main"] {
            project.git(args);
        }
        project
    }

    fn root(&self) -> PathBuf {
        self.sandbox.join("project")
    }

    fn worktree(&self, name: &str) -> PathBuf {
        self.root().join(".claude/worktrees").join(name)
    }

    fn git(&self, args: &str) -> String {
        let output = Command::new("git")
            .args(args.split(' '))
            .current_dir(self.root())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    fn commit_in(&self, name: &str) {
        fs::write(self.worktree(name).join("export.txt"), "work").unwrap();
        self.git(&format!("-C .claude/worktrees/{name} add ."));
        self.git(&format!("-C .claude/worktrees/{name} commit -qm work"));
    }

    /// As if nothing had moved in it for two days.
    fn leave_idle(&self, name: &str) {
        let log = self.root().join(format!(".git/worktrees/{name}/logs/HEAD"));
        let then = SystemTime::now() - Duration::from_secs(2 * 24 * 60 * 60);
        fs::File::options()
            .append(true)
            .open(log)
            .unwrap()
            .set_modified(then)
            .unwrap();
    }

    /// Runs `laravel <command>` from the main checkout.
    async fn run(&self, command: &str) -> (TestCommandResult, ProcessFake) {
        self.run_with(command, process::fake).await
    }

    /// The same, with fakes that go before those that make npm and cargo succeed.
    async fn run_with(&self, command: &str, fakes: impl FnOnce() -> ProcessFake) -> (TestCommandResult, ProcessFake) {
        let root = self.root();
        let app = on_database(environment(), "postgres")
            .with_config(move |config, _| config.app.base_path = root.clone())
            .create();
        app.scope(async || {
            let processes = fakes().with("npm *", "").with("cargo *", "").with("git *", real);
            (app.command(command).await, processes)
        })
        .await
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.sandbox);
    }
}

/// Git itself, where the command asked for it to run.
fn real(asked: &Invocation) -> FakeResult {
    let output = Command::new("git")
        .args(asked.arguments())
        .current_dir(asked.path())
        .output()
        .unwrap();
    process::result()
        .output(String::from_utf8(output.stdout).unwrap())
        .error_output(String::from_utf8(output.stderr).unwrap())
        .exit_code(output.status.code().unwrap())
}

/// The databases on the test's Postgres with this name.
async fn databases(name: &str) -> Option<i64> {
    on_database(environment(), "postgres")
        .create()
        .scope(async || {
            db::query!("SELECT count(*) FROM pg_database WHERE datname = {name}")
                .scalar()
                .await
                .unwrap()
        })
        .await
}

#[tokio::test]
async fn it_cuts_a_branch_from_the_latest_trunk_and_sets_it_up() {
    let project = Project::new();
    project.git("commit -q --allow-empty -m newer");
    project.git("push -q origin main");
    let latest = project.git("rev-parse HEAD");
    project.git("reset -q --hard HEAD~1");

    let (made, processes) = project.run("worktree orders-export").await;

    made.assert_successful()
        .assert_error_output_contains(project.worktree("orders-export").to_str().unwrap());
    let steps: Vec<_> = processes
        .ran()
        .iter()
        .map(|ran| ran.command().to_string())
        .filter(|command| !command.starts_with("git "))
        .collect();
    assert_eq!(
        steps,
        [
            "npm install",
            "cargo run --quiet -- key:generate",
            "cargo run --quiet -- migrate:fresh --seed --force",
        ]
    );
    processes.assert_ran_where(|ran| {
        let database = ran.env("DATABASE_URL");
        ran.command().contains("migrate:fresh")
            && ran.path() == project.worktree("orders-export")
            && database.is_some_and(|url| {
                url.to_string_lossy()
                    .ends_with("/ferriskit_shop_worktree_orders_export")
            })
    });

    let path = ".claude/worktrees/orders-export";
    assert_eq!(project.git(&format!("-C {path} rev-parse HEAD")), latest);
    assert_eq!(
        project.git(&format!("-C {path} rev-parse --abbrev-ref HEAD")),
        "orders-export"
    );
    let env = fs::read_to_string(project.worktree("orders-export").join(".env")).unwrap();
    assert!(env.contains("SHIP_REVIEW=later") && !env.contains("secret"), "{env}");
}

#[tokio::test]
async fn a_setup_that_failed_is_finished_and_a_finished_one_keeps_its_data() {
    let project = Project::new();
    let failing = || {
        process::fake().with(
            "cargo * migrate:fresh *",
            process::result().error_output("no server").exit_code(1),
        )
    };

    let (failed, _) = project.run_with("worktree orders", failing).await;
    failed.assert_failed().assert_error_output_contains("no server");
    let (_, finished) = project.run("worktree orders").await;
    let (_, again) = project.run("worktree orders").await;

    finished.assert_ran("cargo run --quiet -- migrate:fresh --seed --force");
    again
        .assert_not_ran("cargo run --quiet -- migrate:fresh --seed --force")
        .assert_ran("cargo run --quiet -- migrate --force");
}

#[tokio::test]
async fn one_that_shares_the_main_database_is_not_migrated() {
    let project = Project::new();
    project.git("worktree add -q -b orders .claude/worktrees/orders");
    fs::copy(project.root().join(".env"), project.worktree("orders").join(".env")).unwrap();

    let (refused, processes) = project.run("worktree orders").await;

    refused
        .assert_failed()
        .assert_error_output_contains("names no database of its own");
    assert!(processes.ran().iter().all(|ran| !ran.command().starts_with("cargo")));
}

#[tokio::test]
async fn a_name_that_is_not_a_plain_folder_name_is_refused() {
    let project = Project::new();

    for name in ["../outside", "Orders", "a.b", "a_b"] {
        let (refused, _) = project.run(&format!("worktree {name}")).await;
        refused
            .assert_failed()
            .assert_error_output_contains("Name the worktree after the change");
    }
}

#[tokio::test]
async fn a_shipped_one_is_removed_with_its_branch_and_its_database() {
    let project = Project::new();
    project.run("worktree shipped").await.0.assert_successful();
    project.commit_in("shipped");
    project.git("push -q origin shipped:main");
    let database = "ferriskit_shop_worktree_shipped";
    on_database(environment(), "postgres")
        .create()
        .scope(async || {
            db::query!("DROP DATABASE IF EXISTS ferriskit_shop_worktree_shipped")
                .statement()
                .await?;
            db::query!("CREATE DATABASE ferriskit_shop_worktree_shipped")
                .statement()
                .await
        })
        .await
        .unwrap();
    assert_eq!(databases(database).await, Some(1));

    project.run("worktree shipped --remove").await.0.assert_successful();

    assert!(!project.worktree("shipped").exists());
    assert_eq!(project.git("branch --list shipped"), "");
    assert_eq!(databases(database).await, Some(0));
}

#[tokio::test]
async fn one_that_holds_work_is_kept() {
    let project = Project::new();
    project.run("worktree draft").await.0.assert_successful();
    fs::write(project.worktree("draft").join("draft.txt"), "draft").unwrap();
    project.run("worktree unshipped").await.0.assert_successful();
    project.commit_in("unshipped");

    for (name, reason) in [("draft", "uncommitted changes"), ("unshipped", "not on main")] {
        let (refused, _) = project.run(&format!("worktree {name} --remove")).await;
        refused.assert_failed().assert_error_output_contains(reason);
        project.leave_idle(name);
    }
    project.run("worktree another").await.0.assert_successful();

    assert!(project.worktree("draft").exists() && project.worktree("unshipped").exists());
}

#[tokio::test]
async fn finished_ones_are_cleared_but_not_a_recent_one_or_another_tools() {
    let project = Project::new();
    for name in ["finished", "recent"] {
        project.run(&format!("worktree {name}")).await.0.assert_successful();
    }
    project.git("worktree add -q -b other-tool .claude/worktrees/other-tool");
    project.leave_idle("finished");
    project.leave_idle("other-tool");

    let (made, _) = project.run("worktree next").await;

    made.assert_successful()
        .assert_error_output_contains("Removed the finished worktree finished");
    assert!(!project.worktree("finished").exists());
    assert!(project.worktree("recent").exists() && project.worktree("other-tool").exists());
}

#[test]
fn the_npm_package_has_a_name_or_npm_writes_the_worktrees_folder_into_the_lock_file() {
    let name = |file: &str| {
        let contents = fs::read_to_string(file).unwrap();
        serde_json::from_str::<serde_json::Value>(&contents).unwrap()["name"].clone()
    };

    assert!(name("package.json").is_string());
    assert_eq!(name("package.json"), name("package-lock.json"));
}
