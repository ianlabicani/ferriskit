//! What agents are told must be true: every skill is found by its name, every rule file is in the
//! index, and every path and check the guidance names exists. See `.agents/skills/writing-for-agents`.

use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
/// Folders whose paths guidance may name. Not `docs/`: rules also cite the framework's docs that way.
const FOLDERS: [&str; 9] = [
    "src/",
    "tests/",
    "scripts/",
    "resources/",
    "database/",
    ".ai/",
    ".agents/",
    ".claude/",
    ".github/",
];

/// The Laravel for Rust starter's skills. They are upstream's, and their examples name imagined files.
const STARTER_SKILLS: [&str; 8] = [
    "auth-and-authorization",
    "database-and-models",
    "inertia-frontend",
    "queues-and-workflows",
    "testing-laravel-rust-apps",
    "upgrading-laravel-rust",
    "validation-and-input",
    "writing-laravel-rust-apps",
];

fn files_under(folder: &str, extensions: &[&str]) -> Vec<PathBuf> {
    walkdir::WalkDir::new(Path::new(ROOT).join(folder))
        .sort_by_file_name()
        .into_iter()
        .filter_map(Result::ok)
        .map(walkdir::DirEntry::into_path)
        .filter(|path| {
            path.extension()
                .is_some_and(|found| extensions.iter().any(|extension| found == *extension))
        })
        .collect()
}

/// AGENTS.md, the rules, the agents, and FerrisKit's own skills.
fn guidance() -> Vec<(String, String)> {
    [
        vec![Path::new(ROOT).join("AGENTS.md")],
        files_under(".ai", &["md"]),
        files_under(".claude/agents", &["md"]),
        files_under(".agents/skills", &["md"]),
    ]
    .concat()
    .into_iter()
    .map(|path| {
        let name = path.strip_prefix(ROOT).unwrap().display().to_string();
        (name, fs::read_to_string(path).unwrap())
    })
    .filter(|(name, _)| {
        !STARTER_SKILLS
            .iter()
            .any(|skill| name.contains(&format!("skills/{skill}/")))
    })
    .collect()
}

/// The code spans of a Markdown file, outside its fenced blocks.
fn code_spans(markdown: &str) -> Vec<String> {
    let mut fenced = false;
    markdown
        .lines()
        .filter(|line| {
            let fence = line.trim_start().starts_with("```");
            fenced ^= fence;
            !fenced && !fence
        })
        .flat_map(|line| {
            line.split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A path written out in full, so not a glob, a placeholder, or a command.
fn is_path(span: &str) -> bool {
    FOLDERS.iter().any(|folder| span.starts_with(folder)) && !span.contains(['*', '{', '<', ' ', '('])
}

/// Named like one of our checks: four words or more in snake case.
fn is_check(span: &str) -> bool {
    span.split('_').count() >= 4
        && span
            .chars()
            .all(|character| character.is_ascii_lowercase() || character == '_')
}

#[test]
fn every_path_and_check_the_guidance_names_exists() {
    let code: String = ["src", "tests", "scripts"]
        .iter()
        .flat_map(|folder| files_under(folder, &["rs", "mjs"]))
        .map(|path| fs::read_to_string(path).unwrap())
        .collect();
    let mut missing = Vec::new();
    for (file, contents) in guidance() {
        for span in code_spans(&contents) {
            // A skill names its own files from its own folder.
            let beside = Path::new(ROOT).join(&file).with_file_name(&span);
            let path_is_missing = is_path(&span) && !Path::new(ROOT).join(&span).exists() && !beside.exists();
            let check_is_missing = is_check(&span) && !code.contains(&format!("fn {span}("));
            if path_is_missing || check_is_missing {
                missing.push(format!("{file} names `{span}`, which does not exist"));
            }
        }
    }

    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn every_skill_is_named_for_its_folder_and_listed() {
    let agents = fs::read_to_string(Path::new(ROOT).join("AGENTS.md")).unwrap();
    for path in files_under(".agents/skills", &["md"]) {
        if path.file_name().is_none_or(|name| name != "SKILL.md") {
            continue;
        }
        let folder = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let skill = fs::read_to_string(&path).unwrap();

        assert!(
            skill.contains(&format!("\nname: {folder}\n")),
            "{folder}'s name does not match its folder"
        );
        assert!(
            agents.contains(&format!("`{folder}`")),
            "AGENTS.md does not say when to use {folder}"
        );
    }
}

#[test]
fn every_rule_file_is_in_the_index() {
    let index = fs::read_to_string(Path::new(ROOT).join(".ai/rules/index.md")).unwrap();
    for path in files_under(".ai/rules", &["md"]) {
        let file = path.strip_prefix(ROOT).unwrap().display().to_string();
        if file != ".ai/rules/index.md" {
            assert!(
                index.contains(&format!("`{file}`")),
                "{file} has no row in .ai/rules/index.md"
            );
        }
    }
}

#[test]
fn spans_are_told_apart() {
    assert_eq!(code_spans("a `b` c\n```\n`d`\n```\n`e`"), ["b", "e"]);
    assert!(is_path("src/app.rs") && !is_path("src/features/*/actions.rs") && !is_path("docs/spec.md"));
    assert!(is_check("models_are_keyed_by_uuid") && !is_check("lock_for_update"));
}

/// The model and effort each agent may use: `AGENTS.md`, "Sub-agents".
#[test]
fn every_agent_pins_a_model_and_an_effort_in_its_range() {
    let agents = files_under(".claude/agents", &["md"]);
    assert!(!agents.is_empty());
    for path in agents {
        let agent = fs::read_to_string(&path).unwrap();
        let setting = |key: &str| {
            agent
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{key}: ")))
                .unwrap_or_default()
                .to_string()
        };
        let efforts: &[&str] = match setting("model").as_str() {
            "haiku" => &["medium", "high", "xhigh"],
            "sonnet" => &["low", "medium", "high"],
            "opus" => &["low", "medium"],
            "fable" => &["low", "medium", "high", "xhigh"],
            _ => &[],
        };
        assert!(
            efforts.contains(&setting("effort").as_str()),
            "{} pins model `{}` at effort `{}`",
            path.display(),
            setting("model"),
            setting("effort")
        );
    }
}
