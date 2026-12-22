use std::collections::{BTreeSet, HashMap};

use laravel::console::{Console, command};

use super::git::{git, range_ends, run};

const ENFORCEMENT: &str = ".ai/rules/enforcement.md";
const TRAILER: &str = "Weakens-check:";

/// What leaves a test out of the run, in Rust and in Node's test runner.
const SKIP_MARKERS: [&str; 5] = ["#[ignore", ".skip(", ".only(", ".todo(", "skip: true"];

/// Refuse commits that weaken a check listed in .ai/rules/enforcement.md, unless they say why.
#[command("check:weakened")]
pub async fn check_weakened(
    /// The commits to check, as <from>..<to>.
    range: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    match refuse_unexplained(&range, console).await {
        Ok(passed) => Ok(u8::from(!passed)),
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}

/// One protected file a change weakened, and the names a trailer may call it by.
#[derive(Debug, PartialEq)]
struct Weakening {
    names: Vec<String>,
    message: String,
}

/// Whether every weakening in the range is explained by a trailer. The protected files are read
/// from the start of the range, so removing a row together with its test is caught too.
pub async fn refuse_unexplained(range: &str, console: &mut Console) -> laravel::Result<bool> {
    let (base, end) = range_ends(range)?;
    let enforcement = run(&["git", "show", &format!("{base}:{ENFORCEMENT}")]).await?;
    if enforcement.failed() {
        git(
            &["rev-parse", "--verify", &format!("{base}^{{commit}}")],
            "finding the start of the range",
        )
        .await?;
        console.info(format!(
            "No {ENFORCEMENT} at the start of the range, so no check is protected."
        ));
        return Ok(true);
    }

    let references = references(&enforcement.output());
    let files = git(&["ls-tree", "-r", "--name-only", base], "listing the files").await?;
    let renames = renames(base, end).await?;
    let mut weakened = Vec::new();
    for path in protected(&references, &files) {
        let before = git(&["show", &format!("{base}:{path}")], &format!("reading {path}")).await?;
        let now_at = renames.get(path).map_or(path, String::as_str);
        let after = run(&["git", "show", &format!("{end}:{now_at}")]).await?;
        let after = after.successful().then(|| after.output().into_owned());
        weakened.extend(weakening(path, &references, &before, after.as_deref()));
    }
    if weakened.is_empty() {
        console.info("No protected check was weakened.");
        return Ok(true);
    }

    let messages = git(
        &["log", "--format=%B", &format!("{base}..{end}")],
        "reading the commit messages",
    )
    .await?;
    let mut passed = true;
    for Weakening { names, message } in &weakened {
        match reason(&messages, names) {
            Some(reason) => console.warn(format!("{message}. Reason: {reason}")),
            None => {
                passed = false;
                console.error(format!("{message}, without saying why."));
            }
        }
    }
    if !passed {
        console.info(format!(
            "Restore what {ENFORCEMENT} pairs with a rule. If the change is deliberate, add a line to the commit \
             message for each: {TRAILER} <file or test name> <reason>."
        ));
    }

    Ok(passed)
}

/// Every `code span` in the enforcement table.
fn references(enforcement: &str) -> BTreeSet<String> {
    enforcement
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|reference| !reference.contains(char::is_whitespace))
        .map(str::to_string)
        .collect()
}

/// The files the table names, by path or by a folder that ends in `/`.
fn protected<'a>(references: &BTreeSet<String>, files: &'a str) -> Vec<&'a str> {
    files
        .lines()
        .filter(|file| [".rs", ".mjs", ".ts"].iter().any(|extension| file.ends_with(extension)))
        .filter(|file| {
            references.iter().any(|reference| {
                file == reference || (reference.ends_with('/') && file.starts_with(reference.as_str()))
            })
        })
        .collect()
}

fn weakening(path: &str, references: &BTreeSet<String>, before: &str, after: Option<&str>) -> Option<Weakening> {
    let stem = path.rsplit('/').next()?.split('.').next()?;
    let named = |extra: &str, message: String| {
        let names = [path, stem, extra].into_iter().filter(|name| !name.is_empty());
        Some(Weakening {
            names: names.map(ToString::to_string).collect(),
            message,
        })
    };
    let Some(after) = after else {
        return named("", format!("{path} was deleted"));
    };
    let (before, after) = (code(before), code(after));

    let lost = references
        .iter()
        .find(|name| defines(&before, name) && !defines(&after, name));
    if let Some(name) = lost {
        return named(name, format!("{path} no longer has `{name}`"));
    }
    let (had, has) = (count_tests(&before), count_tests(&after));
    if has < had {
        return named("", format!("{path} has {has} tests, down from {had}"));
    }
    let marker = SKIP_MARKERS
        .iter()
        .find(|marker| after.matches(**marker).count() > before.matches(**marker).count())?;

    named(
        "",
        format!("{path} gained `{marker}`, which leaves tests out of the run"),
    )
}

fn defines(code: &str, name: &str) -> bool {
    code.contains(&format!("fn {name}(")) || code.contains(&format!("function {name}("))
}

/// Tests in Rust (`#[test]`, `#[laravel::test]`, `proptest!`) and in Node's runner (`test(`).
fn count_tests(code: &str) -> usize {
    code.lines()
        .map(str::trim_start)
        .map(|line| line.strip_prefix("await ").unwrap_or(line))
        .filter(|line| {
            ["#[test]", "#[laravel::test", "#[tokio::test", "proptest!", "test("]
                .iter()
                .any(|start| line.starts_with(start))
        })
        .count()
}

/// The source without whole-line comments, so a commented-out test counts as removed.
fn code(source: &str) -> String {
    let mut in_block = false;
    let mut kept = String::new();
    for line in source.lines() {
        let trimmed = line.trim_start();
        in_block = in_block || trimmed.starts_with("/*");
        if !in_block && !trimmed.starts_with("//") {
            kept.push_str(line);
            kept.push('\n');
        }
        in_block = in_block && !line.contains("*/");
    }

    kept
}

/// The files git sees as moved, old path to new, so a moved test is compared with its new copy.
async fn renames(base: &str, end: &str) -> laravel::Result<HashMap<String, String>> {
    let status = git(
        &["diff", "--find-renames", "--name-status", base, end],
        "finding moved files",
    )
    .await?;

    Ok(status
        .lines()
        .filter(|line| line.starts_with('R'))
        .filter_map(|line| {
            let mut columns = line.split('\t').skip(1);
            Some((columns.next()?.to_string(), columns.next()?.to_string()))
        })
        .collect())
}

/// The reason a trailer gives for weakening one of these names.
fn reason(messages: &str, names: &[String]) -> Option<String> {
    messages
        .lines()
        .filter_map(|line| line.strip_prefix(TRAILER))
        .filter_map(|trailer| trailer.trim().split_once(char::is_whitespace))
        .find(|(name, reason)| names.iter().any(|known| known == name.trim_matches('`')) && !reason.trim().is_empty())
        .map(|(_, reason)| reason.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "| Rule | `a_rule` in `tests/one.rs` |\n| Other | `tests/group/`, run by `npm test` |";
    const BEFORE: &str = "#[test]\nfn a_rule() {}\n#[laravel::test]\nasync fn another() {}\n";

    fn weakened(after: Option<&str>) -> Option<String> {
        weakening("tests/one.rs", &references(TABLE), BEFORE, after).map(|weakening| weakening.message)
    }

    #[test]
    fn the_table_protects_files_and_folders() {
        let files = "src/app.rs\ntests/group/deep/x.rs\ntests/group/x.snap\ntests/one.rs\ntests/one.rs.bak";

        assert_eq!(
            protected(&references(TABLE), files),
            ["tests/group/deep/x.rs", "tests/one.rs"]
        );
    }

    #[test]
    fn deleting_thinning_skipping_or_commenting_out_is_a_weakening() {
        assert_eq!(weakened(None).unwrap(), "tests/one.rs was deleted");
        assert_eq!(
            weakened(Some("#[test]\nfn a_rule() {}\n")).unwrap(),
            "tests/one.rs has 1 tests, down from 2"
        );
        assert_eq!(
            weakened(Some(&BEFORE.replace("#[laravel::test]", "// #[laravel::test]"))).unwrap(),
            "tests/one.rs has 1 tests, down from 2"
        );
        assert_eq!(
            weakened(Some(&BEFORE.replace("#[test]", "/*\n#[test]\n*/"))).unwrap(),
            "tests/one.rs has 1 tests, down from 2"
        );
        assert!(
            weakened(Some(&BEFORE.replace("#[test]", "#[test]\n#[ignore]")))
                .unwrap()
                .contains("#[ignore")
        );
        assert_eq!(
            weakened(Some(&BEFORE.replace("a_rule", "something_else"))).unwrap(),
            "tests/one.rs no longer has `a_rule`"
        );
    }

    #[test]
    fn adding_tests_is_not() {
        assert_eq!(weakened(Some(BEFORE)), None);
        assert_eq!(weakened(Some(&format!("{BEFORE}#[test]\nfn more() {{}}\n"))), None);
    }

    #[test]
    fn a_trailer_explains_only_the_check_it_names() {
        let names = ["tests/one.rs".to_string(), "one".to_string()];

        assert_eq!(
            reason("Change\n\nWeakens-check: one the rule is gone\n", &names).unwrap(),
            "the rule is gone"
        );
        assert_eq!(reason("Weakens-check: two the rule is gone", &names), None);
        assert_eq!(reason("Weakens-check: one", &names), None);
    }
}
