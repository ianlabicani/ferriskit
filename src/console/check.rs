use std::collections::BTreeSet;
use std::io::ErrorKind;

use laravel::console::{Console, command};
use laravel::process::{Process, ProcessResult};
use serde_json::{Value, json};

/// The most failures listed per tool; the count still covers all of them.
const MAX_FAILURES: usize = 20;

/// Run every check CI runs and print one JSON line per tool.
#[command("check")]
pub async fn check(console: &mut Console) -> laravel::Result<u8> {
    Ok(u8::from(!every_check_passes(console).await))
}

/// Runs every check, printing a JSON line for each, and says whether all of them passed.
pub async fn every_check_passes(console: &mut Console) -> bool {
    let env_keys = env_file_keys();
    let test_command: &[&str] = if nextest_installed().await {
        &["cargo", "nextest", "run", "--no-fail-fast"]
    } else {
        &["cargo", "test", "--no-fail-fast"]
    };

    let tools: [(&str, &[&str], Summarize); 6] = [
        ("fmt", &["cargo", "fmt", "--check"], fmt_failures),
        (
            "clippy",
            &[
                "cargo",
                "clippy",
                "--all-targets",
                "--message-format=json",
                "--",
                "-D",
                "warnings",
            ],
            clippy_failures,
        ),
        ("tests", test_command, test_failures),
        ("types", &["npm", "run", "types:check"], typescript_failures),
        ("lint", &["npm", "run", "check"], tail_failures),
        ("frontend-tests", &["npm", "test"], node_test_failures),
    ];

    let mut failed = Vec::new();
    for (tool, command, summarize) in tools {
        let report = match run(command, &env_keys).await {
            Ok(result) if result.successful() => json!({ "tool": tool, "result": "passed" }),
            Ok(result) => {
                failed.push(tool);
                let failures = summarize(&result);
                json!({
                    "tool": tool,
                    "result": "failed",
                    "errors": failures.len(),
                    "failures": failures.into_iter().take(MAX_FAILURES).collect::<Vec<_>>(),
                })
            }
            Err(error) => {
                failed.push(tool);
                json!({ "tool": tool, "result": "failed", "errors": 1, "failures": [error.to_string()] })
            }
        };
        console.line(report.to_string());
    }

    let result = if failed.is_empty() { "passed" } else { "failed" };
    console.line(json!({ "tool": "check", "result": result, "failed": failed }).to_string());

    failed.is_empty()
}

type Summarize = fn(&ProcessResult) -> Vec<String>;

/// Children run without the variables the app loaded from `.env`, so a test run reads
/// `.env.testing` and the test overrides instead of inheriting, say, `APP_ENV=local`.
async fn run(command: &[&str], env_keys: &[String]) -> laravel::Result<ProcessResult> {
    env_keys
        .iter()
        .fold(Process::new(command.iter().copied()).forever(), |process, key| {
            process.remove_env(key)
        })
        .run()
        .await
}

async fn nextest_installed() -> bool {
    match Process::new(["cargo", "nextest", "--version"]).run().await {
        Ok(result) => result.successful(),
        Err(error) => !error
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io| io.kind() == ErrorKind::NotFound),
    }
}

/// The variables the app loaded from `.env`, which child processes must not inherit.
pub fn env_file_keys() -> Vec<String> {
    std::fs::read_to_string(laravel::config().app.base_path.join(".env"))
        .map(|contents| parse_env_keys(&contents))
        .unwrap_or_default()
}

fn parse_env_keys(contents: &str) -> Vec<String> {
    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.trim_start_matches("export ").split_once('='))
        .map(|(key, _)| key.trim().to_string())
        .filter(|key| !key.is_empty())
        .collect()
}

fn fmt_failures(result: &ProcessResult) -> Vec<String> {
    let files: BTreeSet<String> = result
        .output()
        .lines()
        .filter_map(|line| line.strip_prefix("Diff in "))
        .map(|location| relative(location.trim_end_matches(':')))
        .collect();

    with_fallback(
        files
            .into_iter()
            .map(|file| format!("{file}: run `cargo fmt`"))
            .collect(),
        result,
    )
}

fn clippy_failures(result: &ProcessResult) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let failures = result
        .output()
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-message")
        .map(|message| message["message"].clone())
        .filter(|message| message["level"] == "error")
        .filter_map(|message| {
            let span = message["spans"]
                .as_array()?
                .iter()
                .find(|span| span["is_primary"] == true)?;
            Some(format!(
                "{}:{}: {}",
                span["file_name"].as_str()?,
                span["line_start"],
                message["message"].as_str()?
            ))
        })
        .filter(|failure| seen.insert(failure.clone()))
        .collect();

    with_fallback(failures, result)
}

fn test_failures(result: &ProcessResult) -> Vec<String> {
    let output = format!("{}\n{}", result.output(), result.error_output());
    let nextest: BTreeSet<String> = output
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("FAIL ["))
        .filter_map(|rest| rest.split_once(") ").map(|(_, test)| test.trim().to_string()))
        .collect();
    // Nextest's captured output repeats libtest's lines, so they count only without nextest.
    let failed = if nextest.is_empty() {
        output
            .lines()
            .filter_map(|line| line.trim_start().strip_prefix("test ")?.strip_suffix(" ... FAILED"))
            .map(str::to_string)
            .collect()
    } else {
        nextest
    };

    if failed.is_empty() {
        let compile_errors: Vec<String> = output
            .lines()
            .filter(|line| line.starts_with("error[") || line.starts_with("error:"))
            .map(str::to_string)
            .collect();
        return with_fallback(compile_errors, result);
    }

    let panics = panic_messages(&output);
    failed
        .into_iter()
        .map(|test| {
            let path = test.rsplit(' ').next().unwrap_or(&test);
            match panics.iter().find(|(thread, _)| thread == path) {
                Some((_, message)) => format!("{test}: {message}"),
                None => test,
            }
        })
        .collect()
}

/// Each panicking test thread's name with the first lines of its message, joined by ` | `.
fn panic_messages(output: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = output.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let thread = line.split("thread '").nth(1)?.split('\'').next()?;
            line.contains("panicked at").then_some(())?;
            let message: Vec<&str> = lines[index + 1..]
                .iter()
                .map(|line| line.trim())
                .take_while(|line| !line.is_empty() && !line.starts_with("note:"))
                .take(5)
                .collect();
            Some((thread.to_string(), message.join(" | ")))
        })
        .collect()
}

fn typescript_failures(result: &ProcessResult) -> Vec<String> {
    let failures = result
        .output()
        .lines()
        .filter(|line| line.contains("error TS"))
        .map(|line| line.trim().to_string())
        .collect();

    with_fallback(failures, result)
}

fn node_test_failures(result: &ProcessResult) -> Vec<String> {
    let failures: BTreeSet<String> = result
        .output()
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("✖ "))
        .filter(|line| !line.starts_with("failing tests"))
        .map(|line| line.split(" (").next().unwrap_or(line).to_string())
        .collect();

    with_fallback(failures.into_iter().collect(), result)
}

fn tail_failures(result: &ProcessResult) -> Vec<String> {
    with_fallback(Vec::new(), result)
}

fn relative(path: &str) -> String {
    let base = laravel::config().app.base_path.canonicalize().unwrap_or_default();
    std::path::Path::new(path)
        .strip_prefix(&base)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| path.to_string())
}

/// The tool failed but its output had nothing the summarizer recognized: keep its last lines.
fn with_fallback(failures: Vec<String>, result: &ProcessResult) -> Vec<String> {
    if !failures.is_empty() {
        return failures;
    }
    let output = format!("{}\n{}", result.output(), result.error_output());
    let lines: Vec<&str> = output.lines().filter(|line| !line.trim().is_empty()).collect();
    let tail = lines.len().saturating_sub(10);

    lines[tail..].iter().map(|line| line.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::parse_env_keys;

    #[test]
    fn env_keys_skip_comments_blanks_and_export() {
        let contents = "# comment\nAPP_ENV=local\n\nexport DB_URL=postgres://x\nEMPTY=\n=orphan\n";

        assert_eq!(parse_env_keys(contents), ["APP_ENV", "DB_URL", "EMPTY"]);
    }
}
