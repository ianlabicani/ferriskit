//! ShipKit's architecture checks. Each check parses source with `syn` and returns violations that
//! name the file, the rule, and the fix. `.ai/rules/enforcement.md` lists every check.

mod use_cases;
mod violation;

use std::fs;
use std::path::Path;

use violation::Violation;

fn report(violations: &[Violation]) {
    let report: Vec<String> = violations.iter().map(ToString::to_string).collect();
    assert!(
        violations.is_empty(),
        "{}\n({} ShipKit rule(s) broken)",
        report.join("\n"),
        violations.len()
    );
}

/// Every `actions.rs` and `queries.rs` under `src/features/`.
fn use_case_files() -> Vec<std::path::PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/features");
    walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .map(|entry| entry.into_path())
        .filter(|path| {
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("actions.rs" | "queries.rs")
            )
        })
        .collect()
}

#[test]
fn actions_and_queries_have_one_public_async_handle() {
    let mut violations = Vec::new();
    for path in use_case_files() {
        let source = fs::read_to_string(&path).unwrap();
        let file = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap()
            .display()
            .to_string();
        violations.extend(use_cases::check(&file, &source));
    }

    report(&violations);
}

mod fixtures {
    use crate::use_cases;

    fn check(name: &str) -> Vec<(String, &'static str)> {
        let source = std::fs::read_to_string(format!(
            "{}/tests/architecture/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        use_cases::check(name, &source)
            .into_iter()
            .map(|v| (v.item, v.rule))
            .collect()
    }

    #[test]
    fn a_canonical_action_passes() {
        assert_eq!(check("good.rs"), vec![]);
    }

    #[test]
    fn a_second_public_method_is_refused() {
        assert_eq!(
            check("two_public_methods.rs"),
            vec![("CreateNoteAction".into(), use_cases::ONE_PUBLIC_METHOD)]
        );
    }

    #[test]
    fn a_use_case_without_handle_is_refused() {
        assert_eq!(
            check("missing_handle.rs"),
            vec![
                ("NoteListQuery".into(), use_cases::ONE_PUBLIC_METHOD),
                ("DeleteNoteAction".into(), use_cases::ONE_PUBLIC_METHOD),
            ]
        );
    }

    #[test]
    fn a_sync_handle_is_refused() {
        assert_eq!(
            check("sync_handle.rs"),
            vec![("NoteListQuery".into(), use_cases::ASYNC_HANDLE)]
        );
    }
}
