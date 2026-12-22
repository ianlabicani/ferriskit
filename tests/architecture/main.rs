//! FerrisKit's architecture checks. Each check parses source with `syn` and returns violations that
//! name the file, the rule, and the fix. `.ai/rules/enforcement.md` lists every check.

mod delivery;
mod delivery_fixtures;
mod flags;
mod layout;
mod migrations;
mod models;
mod props;
mod use_cases;
mod violation;
mod writes;

use std::fs;
use std::path::Path;

use violation::Violation;

fn report(violations: &[Violation]) {
    let report: Vec<String> = violations.iter().map(ToString::to_string).collect();
    assert!(
        violations.is_empty(),
        "{}\n({} rule(s) broken)",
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

#[test]
fn props_types_are_exported_to_typescript() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<(String, String)> = walkdir::WalkDir::new(root.join("src/http/props"))
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|extension| extension == "rs"))
        .map(|entry| {
            let file = entry.path().strip_prefix(root).unwrap().display().to_string();
            (file, fs::read_to_string(entry.path()).unwrap())
        })
        .collect();

    report(&props::check(&files));
}

#[test]
fn models_are_keyed_by_uuid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();
    for entry in walkdir::WalkDir::new(root.join("src"))
        .into_iter()
        .filter_map(Result::ok)
    {
        if entry.path().extension().is_some_and(|extension| extension == "rs") {
            let file = entry.path().strip_prefix(root).unwrap().display().to_string();
            violations.extend(models::check(&file, &fs::read_to_string(entry.path()).unwrap()));
        }
    }

    report(&violations);
}

#[test]
fn flags_start_off_and_are_tested() {
    let tests: String = rust_files("tests")
        .into_iter()
        .filter(|(file, _)| !file.starts_with("tests/architecture/"))
        .map(|(_, source)| source)
        .collect();
    let violations: Vec<Violation> = rust_files("src")
        .iter()
        .flat_map(|(file, source)| flags::check(file, source, &tests))
        .collect();

    report(&violations);
}

#[test]
fn models_are_written_only_through_actions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();
    for entry in walkdir::WalkDir::new(root.join("src"))
        .into_iter()
        .filter_map(Result::ok)
    {
        if entry.path().extension().is_some_and(|extension| extension == "rs") {
            let file = entry.path().strip_prefix(root).unwrap().display().to_string();
            violations.extend(writes::check(&file, &fs::read_to_string(entry.path()).unwrap()));
        }
    }

    report(&violations);
}

mod writes_fixtures {
    use crate::writes;

    fn check(fixture: &str, as_path: &str) -> Vec<String> {
        let path = format!(
            "{}/tests/architecture/fixtures/writes/{fixture}",
            env!("CARGO_MANIFEST_DIR")
        );
        let source = std::fs::read_to_string(path).unwrap();
        writes::check(as_path, &source)
            .into_iter()
            .map(|violation| violation.item)
            .collect()
    }

    #[test]
    fn an_action_writes_one_model_at_a_time() {
        assert_eq!(
            check("good_action.rs", "src/features/demo/actions.rs"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn delivery_code_never_writes_or_trusts_an_actor() {
        assert_eq!(
            check("handler.rs", "src/http/handlers/roles.rs"),
            [
                "destroy: create!",
                "destroy: update!",
                "destroy: .delete()",
                "destroy: .attach()",
                "destroy: Actor::trusted"
            ]
        );
    }

    #[test]
    fn bulk_writes_are_refused_even_in_actions() {
        assert_eq!(
            check("bulk_action.rs", "src/features/demo/actions.rs"),
            [
                "handle: update! on a query",
                "handle: .delete() on a query",
                "handle: Role::upsert",
                "handle: .insert() on a query"
            ]
        );
    }

    #[test]
    fn a_query_only_reads() {
        assert_eq!(check("query.rs", "src/features/demo/queries.rs"), ["handle: .sync()"]);
    }

    #[test]
    fn factories_and_collections_are_not_model_writes() {
        assert_eq!(check("factory.rs", "src/models/post.rs"), Vec::<String>::new());
    }

    #[test]
    fn route_registration_is_not_a_write() {
        assert_eq!(check("routes.rs", "src/routes/web.rs"), Vec::<String>::new());
    }
}

mod props_fixtures {
    use crate::props;

    fn check(name: &str) -> Vec<String> {
        let path = format!(
            "{}/tests/architecture/fixtures/props/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        let source = std::fs::read_to_string(path).unwrap();
        props::check(&[(name.to_string(), source)])
            .into_iter()
            .map(|violation| violation.item)
            .collect()
    }

    #[test]
    fn exported_props_types_pass() {
        assert_eq!(check("exported.rs"), Vec::<String>::new());
    }

    #[test]
    fn a_props_type_missing_from_typescript_is_refused() {
        assert_eq!(check("missing.rs"), vec!["RoleRow".to_string(), "RoleKind".to_string()]);
    }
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

/// Every `.rs` file under `dir` (relative to the crate root), as `(path, source)`.
fn rust_files(dir: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    walkdir::WalkDir::new(root.join(dir))
        .sort_by_file_name()
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|extension| extension == "rs"))
        .map(|entry| {
            let file = entry.path().strip_prefix(root).unwrap().display().to_string();
            (file, fs::read_to_string(entry.path()).unwrap())
        })
        .collect()
}

/// An assistant can be talked into things by what it reads, so a person changes who may do what.
#[test]
fn no_mcp_tool_calls_an_action_that_grants() {
    let violations: Vec<Violation> = rust_files("src/http/mcp")
        .into_iter()
        .flat_map(|(file, source)| {
            ["SyncUserRolesAction", "SyncRolePermissionsAction"]
                .into_iter()
                .filter(|action| source.contains(action))
                .map(|action| Violation {
                    file: file.clone(),
                    item: action.to_string(),
                    rule: "no MCP tool changes who may do what",
                    fix: "leave it to the settings pages; see .ai/rules/mcp.md".to_string(),
                })
                .collect::<Vec<_>>()
        })
        .collect();

    report(&violations);
}

#[test]
fn features_are_laid_out_by_kind_and_know_no_http() {
    let violations: Vec<Violation> = rust_files("src")
        .iter()
        .flat_map(|(file, source)| layout::check(file, source))
        .collect();
    report(&violations);
}

#[test]
fn cascades_have_a_recorded_reason() {
    let violations: Vec<Violation> = rust_files("database/migrations")
        .iter()
        .flat_map(|(file, source)| migrations::check(file, source))
        .collect();
    report(&violations);
}

#[test]
fn handlers_authorize_then_call_one_use_case() {
    let violations: Vec<Violation> = rust_files("src/http/handlers")
        .iter()
        .flat_map(|(file, source)| delivery::handlers(file, source))
        .collect();
    report(&violations);
}

#[test]
fn policies_decide_by_permission() {
    let violations: Vec<Violation> = rust_files("src/features")
        .iter()
        .filter(|(file, _)| file.ends_with("/policies.rs"))
        .flat_map(|(file, source)| delivery::policies(file, source))
        .collect();
    report(&violations);
}

/// The names of the app's `#[model]` structs.
fn model_names() -> Vec<String> {
    let models: Vec<String> = rust_files("src")
        .iter()
        .filter_map(|(_, source)| syn::parse_file(source).ok())
        .flat_map(|file| file.items)
        .filter_map(|item| match item {
            syn::Item::Struct(item)
                if item.attrs.iter().any(|attr| {
                    attr.path()
                        .segments
                        .last()
                        .is_some_and(|segment| segment.ident == "model")
                }) =>
            {
                Some(item.ident.to_string())
            }
            _ => None,
        })
        .collect();
    assert!(models.contains(&"User".to_string()), "found no models: {models:?}");
    models
}

#[test]
fn props_hold_no_models_or_secrets() {
    let models = model_names();
    let violations: Vec<Violation> = [rust_files("src/http/props"), rust_files("src/http/resources")]
        .concat()
        .iter()
        .flat_map(|(file, source)| delivery::props(file, source, &models))
        .collect();
    report(&violations);
}

#[test]
fn api_handlers_bind_no_models() {
    let models = model_names();
    let violations: Vec<Violation> = rust_files("src/http/handlers/api")
        .iter()
        .flat_map(|(file, source)| delivery::api_handlers(file, source, &models))
        .collect();
    report(&violations);
}

#[test]
fn domain_errors_are_rendered() {
    let app = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app.rs")).unwrap();
    report(&delivery::registered_errors(&rust_files("src"), &app));
}

#[test]
fn feature_rule_files_are_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();
    for entry in fs::read_dir(root.join("src/features")).unwrap().filter_map(Result::ok) {
        if !entry.path().is_dir() {
            continue;
        }
        let feature = entry.file_name().to_string_lossy().to_string();
        let rule_file = format!(".ai/rules/features/{}.md", feature.replace('_', "-"));
        let rules = fs::read_to_string(root.join(&rule_file)).unwrap_or_default();
        let files: Vec<(String, String)> = rust_files(&format!("src/features/{feature}"))
            .into_iter()
            .filter(|(file, _)| {
                ["/actions.rs", "/queries.rs", "/errors.rs"]
                    .iter()
                    .any(|name| file.ends_with(name))
            })
            .collect();
        violations.extend(delivery::rule_file(&feature, &files, &rule_file, &rules));
    }
    report(&violations);
}
