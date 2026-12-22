//! `make:feature`, `make:action`, `make:query`, and `make:mcp-tool`: the shape in
//! `src/features/access_control/` and `src/http/mcp/access_control.rs`, empty. What they write
//! compiles, and a new use case's or tool's test fails until it is written.

use std::fs;
use std::path::Path;

use laravel::Error;
use laravel::console::{Console, command};

use super::git::run;

/// A tool named SendInvoice, which `mcp_tool` renames. The tests here compile it and its result, and `tests/mcp/scaffold.rs` its test.
const TOOL_STUB: &str = include_str!("stubs/mcp_tool.rs");
const RESULT_STUB: &str = include_str!("stubs/mcp_result.rs");
const TEST_STUB: &str = include_str!("stubs/mcp_test.rs");

/// Scaffold a feature: its module, its test folder, its rule file, and its row in the rules index.
#[command("make:feature")]
pub async fn make_feature(
    /// The feature's name, such as Billing.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    match feature(&laravel::config().app.base_path, &name) {
        Ok(module) => {
            let rules = kebab(&module);
            console.success(format!("Created src/features/{module}."));
            console.info(format!(
                "Write its vocabulary and rules in .ai/rules/features/{rules}.md. Add writes with `laravel \
                 make:action {name} <Name>` and reads with `laravel make:query {name} <Name>`."
            ));
            Ok(0)
        }
        Err(error) => fail(console, &error),
    }
}

/// Scaffold an Action, the one place a write lives, with a test that fails until it is written.
#[command("make:action")]
pub async fn make_action(
    /// The feature it belongs to, such as Billing.
    feature: String,
    /// What it does, such as SendInvoice.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    make(&feature, &name, Kind::Action, console).await
}

/// Scaffold a Query, the one place a read lives, with a test that fails until it is written.
#[command("make:query")]
pub async fn make_query(
    /// The feature it belongs to, such as Billing.
    feature: String,
    /// What it reads, such as InvoiceList.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    make(&feature, &name, Kind::Query, console).await
}

/// Scaffold an MCP tool for signed-in users, with a test that fails until it is written.
#[command("make:mcp-tool")]
pub async fn make_mcp_tool(
    /// The feature whose Action or Query it calls, such as Billing.
    feature: String,
    /// What it does, such as SendInvoice.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let tool = match mcp_tool(&laravel::config().app.base_path, &feature, &name) {
        Ok(tool) => tool,
        Err(error) => return fail(console, &error),
    };
    format_code(console).await?;
    console.success(format!("Created {tool} in src/http/mcp/{}.rs.", snake(&feature)));
    console.info(
        "Write `authorize` first: until then every call panics, and its test in tests/mcp/tools.rs fails. It asks for confirmation until you give it \
         another EFFECT. The tests there that list every tool, and the count in tests/mcp/protocol.rs, fail until \
         you add it: first read in .ai/rules/mcp.md what no tool may change.",
    );

    Ok(0)
}

async fn make(feature: &str, name: &str, kind: Kind, console: &mut Console) -> laravel::Result<u8> {
    let base = &laravel::config().app.base_path;
    let made = match use_case(base, feature, name, kind) {
        Ok(made) => made,
        Err(error) => return fail(console, &error),
    };
    format_code(console).await?;
    console.success(format!("Created {made} in {}.", kind.file(feature)));
    console.info(format!(
        "Its test in tests/{}/{} fails until you write it. Say what it does in the feature's rule file.",
        snake(feature),
        kind.module_file()
    ));

    Ok(0)
}

async fn format_code(console: &mut Console) -> laravel::Result<()> {
    if run(&["cargo", "fmt"]).await?.failed() {
        console.warn("The new code could not be formatted; run `cargo fmt`.");
    }
    Ok(())
}

fn fail(console: &mut Console, error: &Error) -> laravel::Result<u8> {
    console.error(error.to_string());
    Ok(1)
}

#[derive(Clone, Copy)]
enum Kind {
    Action,
    Query,
}

impl Kind {
    fn suffix(self) -> &'static str {
        match self {
            Self::Action => "Action",
            Self::Query => "Query",
        }
    }

    fn module(self) -> &'static str {
        match self {
            Self::Action => "actions",
            Self::Query => "queries",
        }
    }

    fn module_file(self) -> String {
        format!("{}.rs", self.module())
    }

    fn file(self, feature: &str) -> String {
        format!("src/features/{}/{}", snake(feature), self.module_file())
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Action => "What it writes, and the rules it keeps.",
            Self::Query => "What it reads, and in which order.",
        }
    }
}

/// Adds a signed-in tool to a feature's file under `base`, and returns the name clients call.
fn mcp_tool(base: &Path, feature: &str, name: &str) -> laravel::Result<String> {
    ensure_studly(feature)?;
    ensure_studly(name)?;
    let module = snake(feature);
    let tool = snake(name);
    if tool.contains(|character: char| character.is_ascii_digit()) {
        return Err(Error::msg(format!("A tool's name has only letters; got \"{name}\".")));
    }
    if !base.join("src/features").join(&module).exists() {
        return Err(Error::msg(format!(
            "There is no {feature} feature; create it with `laravel make:feature {feature}`."
        )));
    }
    let folder = base.join("src/http/mcp");
    for file in fs::read_dir(&folder)? {
        if fs::read_to_string(file?.path())?.contains(&format!("const NAME: &'static str = \"{tool}\";")) {
            return Err(Error::msg(format!("The tool {tool} already exists.")));
        }
    }

    let server = folder.join("mod.rs");
    let registered = register(
        &declare(&fs::read_to_string(&server)?, &format!("mod {module};")),
        &format!("    Registered::signed_in::<{module}::{name}>(),"),
    )?;
    let resources = base.join("src/http/resources/mcp.rs");
    let answers = fs::read_to_string(&resources)?;
    let tests = base.join("tests/mcp/tools.rs");
    let tested = fs::read_to_string(&tests)?;
    let source = folder.join(format!("{module}.rs"));
    let existing = fs::read_to_string(&source).unwrap_or_else(|_| {
        format!(
            "//! {feature}'s tools. See `.ai/rules/mcp.md`.\n\nuse laravel::validation::Validate;\nuse \
             serde::Deserialize;\nuse serde_json::{{Value, json}};\n\nuse super::{{Effect, Member, Tool}};\n"
        )
    });
    let title = tool.replace('_', " ");
    let title = title[..1].to_uppercase() + &title[1..];

    let filled = |stub: &str| {
        stub.replace("SendInvoice", name)
            .replace("send_invoice", &tool)
            .replace("Send invoice", &title)
    };

    fs::write(&source, joined(&import_tool_names(&existing, name), &filled(TOOL_STUB)))?;
    fs::write(server, registered)?;
    fs::write(resources, joined(&answers, &filled(RESULT_STUB)))?;
    fs::write(tests, joined(&tested, &filled(TEST_STUB)))?;

    Ok(tool)
}

/// Adds a tool after the last one in `APP`.
fn register(server: &str, registration: &str) -> laravel::Result<String> {
    let unlisted = || Error::msg("APP in src/http/mcp/mod.rs lists no tool to add this one after.");
    let start = server.find("pub const APP:").ok_or_else(unlisted)?;
    let end = server[start..].find("\n};").ok_or_else(unlisted)? + start;
    let last = server[start..end]
        .rfind("Registered::signed_in::<")
        .ok_or_else(unlisted)?
        + start;
    let line_end = server[last..].find('\n').map_or(server.len(), |end| last + end);

    Ok(format!(
        "{}\n{registration}{}",
        &server[..line_end],
        &server[line_end..]
    ))
}

/// Imports what a scaffolded tool needs and the file does not have yet.
fn import_tool_names(source: &str, name: &str) -> String {
    let (before, first) = source.split_at(source.find("\nuse ").map_or(source.len(), |found| found + 1));
    let end = first.rfind("\nuse ").map_or(0, |last| last + 1);
    let end = first[end..].find(";\n").map_or(first.len(), |close| end + close + 2);
    let (imports, after) = first.split_at(end);
    let missing = |lines: &[(&str, &str)]| -> String {
        lines
            .iter()
            .filter(|(_, needed)| {
                !imports
                    .split(|character: char| !character.is_alphanumeric() && character != '_')
                    .any(|word| word == *needed)
            })
            .map(|(module, needed)| format!("use {module}::{needed};\n"))
            .collect()
    };
    let crates = missing(&[
        ("laravel::validation", "Validate"),
        ("serde", "Deserialize"),
        ("serde_json", "Value"),
        ("serde_json", "json"),
    ]);
    let own = missing(&[
        ("super", "Effect"),
        ("super", "Member"),
        ("super", "Tool"),
        ("crate::http::resources::mcp", &format!("{name}Result")),
    ]);
    let gap = if imports.starts_with("use super") && !crates.is_empty() {
        "\n"
    } else {
        ""
    };

    format!("{before}{crates}{gap}{imports}{own}{after}")
}

/// Creates the feature under `base` and returns its module's name.
fn feature(base: &Path, name: &str) -> laravel::Result<String> {
    ensure_studly(name)?;
    let module = snake(name);
    let title = module.replace('_', " ");
    let rule_file = format!(".ai/rules/features/{}.md", kebab(&module));
    let folder = base.join("src/features").join(&module);
    if folder.exists() || base.join(&rule_file).exists() || base.join("tests").join(&module).exists() {
        return Err(Error::msg(format!("The {name} feature already exists.")));
    }

    let features = base.join("src/features/mod.rs");
    let declared = declare(&fs::read_to_string(&features)?, &format!("pub mod {module};"));
    let index = base.join(".ai/rules/index.md");
    let indexed = index_row(&fs::read_to_string(&index)?, &module, &rule_file);

    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("mod.rs"),
        format!("//! What {name} is, in one sentence. See `{rule_file}`.\n"),
    )?;
    fs::create_dir_all(base.join("tests").join(&module))?;
    fs::write(
        base.join("tests").join(&module).join("main.rs"),
        format!("//! {name}: its use cases, and a file for each of its pages.\n"),
    )?;
    let heading = title[..1].to_uppercase() + &title[1..];
    fs::write(
        base.join(&rule_file),
        format!(
            "---\npaths:\n    - 'src/features/{module}/**'\n    - 'tests/{module}/**'\n---\n\n# {heading}\n\nWhat it \
             is, in one sentence. Code in `src/features/{module}/`, tests in `tests/{module}/`.\n\n## \
             Vocabulary\n\n- **Term**: what it means here, and nowhere else.\n\n## Rules\n\n| Rule | Where |\n| --- | \
             --- |\n\n## Actions and Queries\n"
        ),
    )?;
    fs::write(features, declared)?;
    fs::write(index, indexed)?;

    Ok(module)
}

/// Adds an Action or a Query to a feature under `base`, and returns its full name.
fn use_case(base: &Path, feature: &str, name: &str, kind: Kind) -> laravel::Result<String> {
    ensure_studly(feature)?;
    ensure_studly(name)?;
    let module = snake(feature);
    let name = format!("{}{}", name.strip_suffix(kind.suffix()).unwrap_or(name), kind.suffix());
    let folder = base.join("src/features").join(&module);
    let Ok(public) = fs::read_to_string(folder.join("mod.rs")) else {
        return Err(Error::msg(format!(
            "There is no {feature} feature; create it with `laravel make:feature {feature}`."
        )));
    };
    let source = folder.join(kind.module_file());
    let existing = fs::read_to_string(&source).unwrap_or_default();
    if existing.contains(&format!("struct {name};")) {
        return Err(Error::msg(format!("{name} already exists.")));
    }

    fs::write(
        &source,
        joined(
            &existing,
            &format!(
                "/// {}\npub struct {name};\n\nimpl {name} {{\n    pub async fn handle(&self) -> laravel::Result<()> \
                 {{\n        todo!(\"write {name}, and pass it what it needs\")\n    }}\n}}\n",
                kind.summary()
            ),
        ),
    )?;
    let public = declare(&public, &format!("mod {};", kind.module()));
    fs::write(folder.join("mod.rs"), export(&public, kind.module(), &name))?;

    let tests = base.join("tests").join(&module);
    let main = fs::read_to_string(tests.join("main.rs"))?;
    fs::write(
        tests.join("main.rs"),
        declare(&main, &format!("mod {};", kind.module())),
    )?;
    let test_file = tests.join(kind.module_file());
    let existing = fs::read_to_string(&test_file).unwrap_or_default();
    let import = format!("use app::features::{module}::{name};\n");
    let prelude = "use laravel::testing::prelude::*;\n";
    let imports = if existing.contains(prelude) {
        existing.replacen(prelude, &format!("{import}{prelude}"), 1)
    } else {
        joined(&format!("{import}{prelude}"), &existing)
    };
    let test = snake(name.strip_suffix(kind.suffix()).unwrap_or(&name));
    fs::write(
        test_file,
        joined(
            &imports,
            &format!(
                "#[laravel::test]\nasync fn {test}(_app: Application) -> laravel::Result<()> {{\n    \
                 {name}.handle().await\n}}\n"
            ),
        ),
    )?;

    let rule_file = base.join(format!(".ai/rules/features/{}.md", kebab(&module)));
    let rules = fs::read_to_string(&rule_file)?;
    let separator = if rules.trim_end().ends_with("## Actions and Queries") {
        "\n\n"
    } else {
        "\n"
    };
    fs::write(
        rule_file,
        format!("{}{separator}- `{name}`: what it does.\n", rules.trim_end()),
    )?;

    Ok(name)
}

fn ensure_studly(name: &str) -> laravel::Result<()> {
    let starts_upper = name.starts_with(|first: char| first.is_ascii_uppercase());
    if starts_upper && name.chars().all(|character| character.is_ascii_alphanumeric()) {
        return Ok(());
    }

    Err(Error::msg(format!(
        "Names are written like Billing or SendInvoice; got \"{name}\"."
    )))
}

fn snake(name: &str) -> String {
    let mut snake = String::new();
    for (index, character) in name.chars().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.push(character.to_ascii_lowercase());
    }

    snake
}

fn kebab(module: &str) -> String {
    module.replace('_', "-")
}

/// Two parts of a file with one blank line between them.
fn joined(first: &str, second: &str) -> String {
    if first.trim().is_empty() || second.trim().is_empty() {
        return format!("{first}{second}");
    }

    format!("{}\n\n{second}", first.trim_end())
}

/// Adds a `mod` line beside the others, in order, unless it is there.
fn declare(source: &str, declaration: &str) -> String {
    let mut lines: Vec<&str> = source.lines().collect();
    if lines.contains(&declaration) {
        return source.to_string();
    }
    let is_module = |line: &str| line.ends_with(';') && (line.starts_with("mod ") || line.starts_with("pub mod "));
    let after = lines.iter().rposition(|line| is_module(line) && *line < declaration);
    let first = lines.iter().position(|line| is_module(line));
    match (after, first) {
        (Some(after), _) => lines.insert(after + 1, declaration),
        (None, Some(first)) => lines.insert(first, declaration),
        (None, None) => {
            let docs = lines.iter().take_while(|line| line.starts_with("//!")).count();
            lines.insert(docs, declaration);
            lines.insert(docs, "");
        }
    }

    lines.join("\n") + "\n"
}

/// Adds a name to `pub use {module}::{..};`, or adds that line. rustfmt lays it out afterwards.
fn export(source: &str, module: &str, name: &str) -> String {
    let start = format!("pub use {module}::");
    let Some((before, rest)) = source.split_once(&start) else {
        let line = format!("{start}{name};\n");
        return match source.lines().last() {
            Some(last) if last.ends_with(';') && !last.starts_with("mod ") => format!("{}\n{line}", source.trim_end()),
            _ => joined(source, &line),
        };
    };
    let (names, after) = rest.split_once(';').unwrap_or((rest, ""));
    let mut names: Vec<&str> = names
        .split(['{', '}', ',', '\n'])
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    names.push(name);
    names.sort_unstable();

    format!("{before}{start}{{{}}};{after}", names.join(", "))
}

/// Adds the feature's row after the last feature row.
fn index_row(index: &str, module: &str, rule_file: &str) -> String {
    let row = format!("| `src/features/{module}/**`, `tests/{module}/**` | `{rule_file}` |");
    let mut lines: Vec<&str> = index.trim_end().lines().collect();
    let last = lines
        .iter()
        .rposition(|line| line.contains(".ai/rules/features/"))
        .map_or(lines.len(), |last| last + 1);
    lines.insert(last, &row);

    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scaffolded tool, compiled as it is written.
    mod scaffolded {
        use laravel::str::Uuid;
        use laravel::validation::Validate;
        use serde::{Deserialize, Serialize};
        use serde_json::{Value, json};

        use crate::http::mcp::{Effect, Member, Registered, Tool};

        include!("stubs/mcp_tool.rs");
        include!("stubs/mcp_result.rs");

        #[test]
        fn describes_each_field_it_answers_with() {
            let answer = serde_json::to_value(SendInvoiceResult { id: Uuid::nil() }).unwrap();
            let definition = (Registered::signed_in::<SendInvoice>().definition)();

            for field in answer.as_object().unwrap().keys() {
                assert!(definition["outputSchema"]["properties"][field].is_object(), "{field}");
            }
            assert_eq!(definition["annotations"]["destructiveHint"], true);
        }
    }

    /// A folder with the two files every scaffold edits, removed when dropped.
    struct App(std::path::PathBuf);

    impl App {
        fn new(name: &str) -> Self {
            let base = std::env::temp_dir().join(format!("ferriskit-make-{name}-{}", std::process::id()));
            fs::create_dir_all(base.join("src/features")).unwrap();
            fs::create_dir_all(base.join(".ai/rules/features")).unwrap();
            fs::write(
                base.join("src/features/mod.rs"),
                "//! Features.\n\npub mod accounts;\npub mod mailbox;\n",
            )
            .unwrap();
            fs::write(
                base.join(".ai/rules/index.md"),
                "| Applies to | Rule file |\n| --- | --- |\n| `src/features/accounts/**` | \
                 `.ai/rules/features/accounts.md` |\n",
            )
            .unwrap();
            Self(base)
        }

        fn read(&self, path: &str) -> String {
            fs::read_to_string(self.0.join(path)).unwrap()
        }
    }

    impl Drop for App {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_feature_is_declared_and_indexed() {
        let app = App::new("feature");

        assert_eq!(feature(&app.0, "GiftCards").unwrap(), "gift_cards");

        assert_eq!(
            app.read("src/features/mod.rs"),
            "//! Features.\n\npub mod accounts;\npub mod gift_cards;\npub mod mailbox;\n"
        );
        assert!(app.read(".ai/rules/index.md").ends_with(
            "| `src/features/gift_cards/**`, `tests/gift_cards/**` | `.ai/rules/features/gift-cards.md` |\n"
        ));
        assert!(app.read(".ai/rules/features/gift-cards.md").contains("# Gift cards"));
        assert!(feature(&app.0, "GiftCards").is_err(), "a feature is never overwritten");
        assert!(feature(&app.0, "gift-cards").is_err(), "names are StudlyCase");
    }

    #[test]
    fn use_cases_are_exported_tested_and_listed() {
        let app = App::new("use-case");
        assert!(
            use_case(&app.0, "Billing", "SendInvoice", Kind::Action).is_err(),
            "the feature comes first"
        );
        feature(&app.0, "Billing").unwrap();

        use_case(&app.0, "Billing", "SendInvoice", Kind::Action).unwrap();
        use_case(&app.0, "Billing", "CancelInvoiceAction", Kind::Action).unwrap();
        use_case(&app.0, "Billing", "InvoiceList", Kind::Query).unwrap();

        let module = app.read("src/features/billing/mod.rs");
        assert!(module.contains("mod actions;\nmod queries;\n"), "{module}");
        assert!(
            module.contains("pub use actions::{CancelInvoiceAction, SendInvoiceAction};"),
            "{module}"
        );
        assert!(module.contains("pub use queries::InvoiceListQuery;"), "{module}");
        let tests = app.read("tests/billing/actions.rs");
        assert_eq!(tests.matches("use laravel::testing::prelude::*;").count(), 1);
        assert!(tests.contains("async fn cancel_invoice("), "{tests}");
        assert!(
            app.read("tests/billing/main.rs")
                .contains("mod actions;\nmod queries;\n")
        );
        assert!(app.read(".ai/rules/features/billing.md").ends_with(
            "## Actions and Queries\n\n- `SendInvoiceAction`: what it does.\n- `CancelInvoiceAction`: what it \
             does.\n- `InvoiceListQuery`: what it does.\n"
        ));
        assert!(
            use_case(&app.0, "Billing", "SendInvoice", Kind::Action).is_err(),
            "never overwritten"
        );
    }
    #[test]
    fn a_tool_with_no_place_in_app_is_refused() {
        let tool = "    Registered::signed_in::<billing::SendInvoice>(),";
        for server in [
            "const TOOLS: T = [\n    Registered::signed_in::<T>(),\n};\n",
            "pub const APP: S = S {\n    tools: &[],\n};\n// Registered::signed_in::<T>()\n",
            "pub const APP: S = S { tools: &[Registered::signed_in::<T>()] };\n",
        ] {
            assert!(register(server, tool).is_err(), "{server}");
        }
    }

    #[test]
    fn a_tool_is_registered_answered_and_tested() {
        let app = App::new("mcp-tool");
        for (path, contents) in [
            (
                "src/http/mcp/mod.rs",
                "//! Servers.\n\nmod accounts;\nmod tool;\n\npub const APP: S = S {\ntools: &[\n    \
                 Registered::signed_in::<accounts::ShowMyProfile>(),\n],\n};\n// Registered::signed_in::<T>()\n",
            ),
            (
                "src/http/mcp/accounts.rs",
                "//! Whose use it is.\n\nuse serde_json::{Value, json};\n\nuse super::{\n    Effect, Member, Tool,\n};\n\nconst NAME: &'static str = \
                 \"show_my_profile\";\n",
            ),
            ("src/http/resources/mcp.rs", "use serde::Serialize;\n"),
            ("tests/mcp/tools.rs", "use crate::support::{member, ok, refused};\n"),
        ] {
            let path = app.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        assert!(
            mcp_tool(&app.0, "Billing", "SendInvoice").is_err(),
            "the feature comes first"
        );
        feature(&app.0, "Billing").unwrap();
        fs::create_dir_all(app.0.join("src/features/accounts")).unwrap();

        assert_eq!(mcp_tool(&app.0, "Billing", "SendInvoice").unwrap(), "send_invoice");
        assert_eq!(mcp_tool(&app.0, "Accounts", "CloseAccount").unwrap(), "close_account");

        let server = app.read("src/http/mcp/mod.rs");
        assert!(server.contains("mod accounts;\nmod billing;\nmod tool;\n"), "{server}");
        assert!(
            server.contains(
                "    Registered::signed_in::<accounts::ShowMyProfile>(),\n    \
                 Registered::signed_in::<billing::SendInvoice>(),\n    \
                 Registered::signed_in::<accounts::CloseAccount>(),\n],"
            ),
            "{server}"
        );
        let billing = app.read("src/http/mcp/billing.rs");
        assert!(
            billing.contains("const TITLE: &'static str = \"Send invoice\";"),
            "{billing}"
        );
        assert!(
            billing.contains("Effect::Consequential"),
            "the careful effect is the default"
        );
        let accounts = app.read("src/http/mcp/accounts.rs");
        assert!(
            accounts.starts_with(
                "//! Whose use it is.\n\nuse laravel::validation::Validate;\nuse serde::Deserialize;\nuse \
                 serde_json::{Value, json};\n\nuse super::{\n    Effect, Member, Tool,\n};\nuse \
                 crate::http::resources::mcp::CloseAccountResult;\n\nconst"
            ),
            "{accounts}"
        );
        assert!(
            app.read("src/http/resources/mcp.rs")
                .contains("pub struct SendInvoiceResult {")
        );
        assert!(app.read("tests/mcp/tools.rs").contains("async fn send_invoice("));

        assert!(mcp_tool(&app.0, "Billing", "SendInvoice").is_err(), "never overwritten");
        assert!(
            mcp_tool(&app.0, "Billing", "ShowMyProfile").is_err(),
            "names are unique across files"
        );
        assert!(
            mcp_tool(&app.0, "Billing", "Send2").is_err(),
            "tool names have no digits"
        );
    }
}
