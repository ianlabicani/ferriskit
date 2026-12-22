use laravel::process::{self, ProcessFake};
use laravel::str::Str;

pub const BASE: &str = "1111111111111111111111111111111111111111";
pub const END: &str = "2222222222222222222222222222222222222222";

/// GitHub is reachable and the agents are installed. A test's own fakes go first: the first match wins.
pub fn with_github(processes: ProcessFake) -> ProcessFake {
    processes
        .with("git remote get-url origin", "git@github.com:acme/shop.git\n")
        .with("gh --version", "gh 2")
        .with("gh auth status", "")
        .with("codex --version", "codex 1")
        .with("claude --version", "claude 1")
}

/// A git directory of the test's own, because `ship` really locks a file in it.
pub fn git_directory() -> String {
    let path = format!("{}/ship-{}", env!("CARGO_TARGET_TMPDIR"), laravel::str::uuid());
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// A range with one commit, whose ends resolve to [`BASE`] and [`END`].
pub fn with_commits(processes: ProcessFake) -> ProcessFake {
    processes
        .with("git rev-parse * --git-common-dir", git_directory())
        .with("git rev-parse --abbrev-ref HEAD", "main\n")
        .with("git rev-parse HEAD", END)
        .with("git rev-parse origin/main", BASE)
        .with("git rev-parse --verify *2222222*", END)
        .with("git rev-parse --verify *b'*", END)
        .with("git rev-parse --verify *HEAD*", END)
        .with("git rev-parse --verify *", BASE)
        .with("git rev-list --count *", "1\n")
        .with("git log '--format=%B' *", "Add roles\n\nRefs #41\n")
        .with(
            "git log '--format=%at' *",
            laravel::now().timestamp().as_second().to_string(),
        )
        .with("git log *", "2222222 Add roles\n")
        .with("git diff --numstat *", "10\t2\tsrc/app.rs\n")
        .with("git diff --name-only *--diff-filter*", "")
        .with("git diff --name-only *", "src/app.rs\n")
        .with("git diff *", "+a line\n")
}

/// One axis's answer from Codex.
pub fn codex(findings: &str, report: &str) -> String {
    format!(r#"{{"findings":[{findings}],"report":"{report}"}}"#)
}

/// The same answer in Claude Code's result envelope.
pub fn claude(findings: &str, report: &str) -> String {
    format!(r#"{{"result":"done","structured_output":{}}}"#, codex(findings, report))
}

pub const FIX_FIRST: &str = r#"{"severity":"fix-first","summary":"tests/one.rs: the check was removed"}"#;
pub const NOTE: &str = r#"{"severity":"note","summary":"src/app.rs: fine"}"#;

pub fn fake() -> ProcessFake {
    process::fake().prevent_stray_processes()
}

/// The fake's own assertions compare whole command lines; these take the patterns `with` takes.
pub trait MatchingAssertions {
    fn times_matching(&self, pattern: &str) -> usize;

    #[track_caller]
    fn assert_ran_matching(&self, pattern: &str) -> &Self {
        assert!(self.times_matching(pattern) > 0, "nothing ran matching `{pattern}`");
        self
    }

    #[track_caller]
    fn assert_none_ran_matching(&self, pattern: &str) -> &Self {
        assert_eq!(self.times_matching(pattern), 0, "`{pattern}` ran");
        self
    }

    #[track_caller]
    fn assert_times_matching(&self, pattern: &str, times: usize) -> &Self {
        assert_eq!(self.times_matching(pattern), times, "how often `{pattern}` ran");
        self
    }
}

impl MatchingAssertions for ProcessFake {
    fn times_matching(&self, pattern: &str) -> usize {
        self.ran()
            .iter()
            .filter(|process| process.command().resembles(pattern))
            .count()
    }
}
