use laravel::config::Section;

/// How changes reach the trunk, and how they are reviewed. See `.ai/rules/branches.md`.
#[derive(Debug, Clone, Section)]
pub struct Workflow {
    /// The one branch every change is pushed to.
    #[env("WORKFLOW_TRUNK", default = "main")]
    pub trunk: String,
    /// Opt into human approval before a merge: `ship` then opens a pull request instead of pushing.
    #[env("WORKFLOW_REQUIRE_APPROVAL", default = false)]
    pub require_approval: bool,
    /// The approving reviews a pull request needs when `require_approval` is on.
    #[env("WORKFLOW_APPROVALS", default = 1)]
    pub approvals: u32,
    /// When `ship` reviews what it pushed: `now`, `ci` (GitHub Actions), or `later`.
    #[env("SHIP_REVIEW", default = "now")]
    pub ship_review: String,
    /// `ship` warns above this many changed lines, generated files aside; 0 turns it off.
    #[env("SHIP_BATCH_LINES", default = 400)]
    pub batch_lines: u64,
    /// `ship` warns when the oldest commit is older than this; 0 turns it off.
    #[env("SHIP_MAX_AGE_HOURS", default = 24)]
    pub max_age_hours: i64,
    /// `doctor` warns about a `review` issue open longer than this; 0 turns it off.
    #[env("REVIEW_ISSUE_DAYS", default = 2)]
    pub review_issue_days: i64,
}

/// The fresh, read-only agent session that reviews a range of commits.
#[derive(Debug, Clone, Section)]
pub struct Review {
    /// `codex` or `claude`.
    #[env("REVIEW_RUNNER", default = "codex")]
    pub runner: String,
    /// Tried when the runner is missing or fails, such as at a usage limit; `none` turns it off.
    #[env("REVIEW_FALLBACK", default = "claude")]
    pub fallback: String,
    #[env("REVIEW_CLAUDE_MODEL", default = "sonnet")]
    pub claude_model: String,
    #[env("REVIEW_CLAUDE_EFFORT", default = "low")]
    pub claude_effort: String,
    /// Empty uses Codex's own default.
    #[env("REVIEW_CODEX_MODEL", default = "gpt-6-luna")]
    pub codex_model: String,
    #[env("REVIEW_CODEX_EFFORT", default = "medium")]
    pub codex_effort: String,
    #[env("REVIEW_TIMEOUT_SECONDS", default = 1800)]
    pub timeout_seconds: i64,
}
