//! The independent agent sessions that review a range: each axis, Standards and Spec, is its own
//! fresh, read-only session that did not write the code.

use laravel::Error;
use laravel::process::{Process, ProcessResult};
use laravel::task;
use laravel::time::ToSpan;
use serde::Deserialize;
use serde_json::{Value, json};

use super::check::env_file_keys;
use super::git::installed;
use crate::config::workflow::Review as Settings;

/// How a finding is dealt with. `FixFirst` is a weakened check, test, or guidance, or a broken
/// invariant: the next increment fixes or reverts it before anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    FixFirst,
    FixNext,
    Note,
}

impl Severity {
    pub const ALL: [Self; 3] = [Self::FixFirst, Self::FixNext, Self::Note];

    pub fn label(self) -> &'static str {
        match self {
            Self::FixFirst => "fix-first",
            Self::FixNext => "fix-next",
            Self::Note => "note",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Finding {
    pub severity: Severity,
    pub summary: String,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Review {
    pub findings: Vec<Finding>,
    pub report: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reviewer {
    Codex,
    Claude,
}

impl Reviewer {
    fn named(name: &str) -> laravel::Result<Self> {
        match name {
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            _ => Err(Error::msg(format!(
                "There is no review runner \"{name}\"; set REVIEW_RUNNER and REVIEW_FALLBACK to codex or claude."
            ))),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Claude => "Claude Code",
        }
    }

    fn binary(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }

    /// The repository secret a review in GitHub Actions signs in with.
    pub fn secret(self) -> &'static str {
        match self {
            Self::Codex => "OPENAI_API_KEY",
            Self::Claude => "ANTHROPIC_API_KEY",
        }
    }

    /// Reviews on both axes at once. The app's own `.env` is kept from the sessions.
    pub async fn review(self, settings: &Settings, prompts: &Prompts, schema_file: &str) -> laravel::Result<Review> {
        let (standards, spec) = task::try_join!(
            self.session(settings, &prompts.standards, schema_file).run(),
            self.session(settings, &prompts.spec, schema_file).run(),
        )?;
        let (standards, spec) = (self.read("Standards", &standards)?, self.read("Spec", &spec)?);

        Ok(Review {
            findings: [standards.findings, spec.findings].concat(),
            report: format!(
                "## Standards\n\n{}\n\n## Spec\n\n{}",
                standards.report.trim(),
                spec.report.trim()
            ),
        })
    }

    fn session(self, settings: &Settings, prompt: &str, schema_file: &str) -> Process {
        let mut command: Vec<String> = vec![self.binary().into()];
        let mut add = |arguments: &[&str]| command.extend(arguments.iter().map(ToString::to_string));
        match self {
            Self::Codex => {
                add(&["exec", "--ignore-user-config", "--ignore-rules", "--ephemeral"]);
                add(&["--sandbox", "read-only", "--output-schema", schema_file]);
                if !settings.codex_model.is_empty() {
                    add(&["--model", &settings.codex_model]);
                }
                if !settings.codex_effort.is_empty() {
                    add(&["-c", &format!("model_reasoning_effort=\"{}\"", settings.codex_effort)]);
                }
                add(&["-"]);
            }
            Self::Claude => {
                add(&["-p", "--output-format", "json", "--json-schema", &schema().to_string()]);
                add(&["--permission-mode", "dontAsk", "--allowedTools", "Read Glob Grep"]);
                add(&["--model", &settings.claude_model, "--effort", &settings.claude_effort]);
                add(&["--no-session-persistence"]);
            }
        }

        env_file_keys()
            .iter()
            .fold(Process::new(command), |process, key| process.remove_env(key))
            .timeout(settings.timeout_seconds.seconds())
            .input(prompt.to_string())
    }

    fn read(self, axis: &str, result: &ProcessResult) -> laravel::Result<Review> {
        let output: Value = serde_json::from_str(result.output().trim()).unwrap_or_default();
        let answer = match self {
            Self::Codex => output.clone(),
            Self::Claude => output["structured_output"].clone(),
        };
        if result.successful()
            && let Ok(review) = serde_json::from_value(answer)
        {
            return Ok(review);
        }

        let errors = result.error_output();
        let reason = output["result"]
            .as_str()
            .or_else(|| errors.lines().rev().find(|line| line.starts_with("ERROR:")))
            .or_else(|| errors.lines().rev().find(|line| !line.trim().is_empty()))
            .unwrap_or("Run it again.");
        Err(Error::msg(format!("the {axis} reviewer gave no result: {reason}")))
    }
}

/// What each axis's session is asked.
pub struct Prompts {
    pub standards: String,
    pub spec: String,
}

/// The configured runners, the preferred one first.
pub fn configured(settings: &Settings) -> laravel::Result<Vec<Reviewer>> {
    let mut chain = vec![Reviewer::named(settings.runner.trim())?];
    let fallback = settings.fallback.trim();
    if !["", "none"].contains(&fallback) {
        let fallback = Reviewer::named(fallback)?;
        if !chain.contains(&fallback) {
            chain.push(fallback);
        }
    }

    Ok(chain)
}

/// The configured runners that are installed, or an error saying what to install.
pub async fn available(settings: &Settings) -> laravel::Result<Vec<Reviewer>> {
    let mut found = Vec::new();
    for reviewer in configured(settings)? {
        if installed(reviewer.binary()).await {
            found.push(reviewer);
        }
    }
    if found.is_empty() {
        return Err(Error::msg(
            "No configured review runner is installed. Install Codex (https://developers.openai.com/codex) or Claude \
             Code (https://code.claude.com), and set REVIEW_RUNNER to it.",
        ));
    }

    Ok(found)
}

/// The JSON Schema of one axis's answer. Codex refuses a schema that allows other properties.
pub fn schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["findings", "report"],
        "properties": {
            "report": { "type": "string" },
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["severity", "summary"],
                    "properties": {
                        "severity": { "type": "string", "enum": Severity::ALL.map(Severity::label) },
                        "summary": { "type": "string" },
                    },
                },
            },
        },
    })
}
