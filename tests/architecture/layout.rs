//! Where a feature's types live, and that a feature never reaches into HTTP. See
//! `.ai/rules/domain.md` and `.ai/rules/factories.md`.

use syn::visit::{self, Visit};
use syn::{Attribute, Ident, Item, UseTree};

use crate::violation::Violation;

pub const NO_HTTP: &str = "a feature never depends on the request, the session, or src/http/";
pub const IN_ITS_FILE: &str = "each kind of type lives in its own file of the feature";
pub const HAS_FACTORY: &str = "every model has a factory beside it";

const HTTP_NAMES: [&str; 3] = ["Request", "Session", "axum"];

/// Files that may know HTTP, each with the reason.
const ALLOWED_HTTP: &[(&str, &str)] = &[(
    "src/features/access_control/actor.rs",
    "the extractor that turns the signed-in user into an Actor, so handlers can ask for one",
)];

pub fn check(file: &str, source: &str) -> Vec<Violation> {
    let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
    let in_feature = file.starts_with("src/features/");
    let mut violations = Vec::new();
    let mut violate = |item: String, rule, fix: String| {
        violations.push(Violation {
            file: file.to_string(),
            item,
            rule,
            fix,
        });
    };

    if (in_feature || file.starts_with("src/models/")) && !ALLOWED_HTTP.iter().any(|(allowed, _)| *allowed == file) {
        let mut http = HttpPaths(Vec::new());
        http.visit_file(&parsed);
        if let Some(path) = http.0.first() {
            violate(
                path.clone(),
                NO_HTTP,
                "take the value it needs as a parameter, and read the request in the handler".to_string(),
            );
        }
    }

    for item in &parsed.items {
        let (name, attributes, home) = match item {
            Item::Struct(item) => {
                let name = item.ident.to_string();
                let home = if name.ends_with("Action") {
                    Some("actions.rs")
                } else if name.ends_with("Query") {
                    Some("queries.rs")
                } else if marked(&item.attrs, "model") {
                    Some("models.rs")
                } else {
                    None
                };
                (name, &item.attrs, home)
            }
            Item::Impl(item) if marked(&item.attrs, "policy") => {
                ("policy".to_string(), &item.attrs, Some("policies.rs"))
            }
            _ => continue,
        };
        let shared_model = file.starts_with("src/models/") && home == Some("models.rs");
        if let Some(home) = home
            && !shared_model
            && !(in_feature && file.ends_with(&format!("/{home}")))
        {
            violate(
                name.clone(),
                IN_ITS_FILE,
                format!("move it to src/features/{{feature}}/{home}"),
            );
        }
        if marked(attributes, "model") && !has_factory(&parsed.items, &name) {
            violate(
                name.clone(),
                HAS_FACTORY,
                format!("add `#[factory({name})] pub struct {name}Factory;`; see .ai/rules/factories.md"),
            );
        }
    }

    violations
}

fn marked(attributes: &[Attribute], name: &str) -> bool {
    attributes.iter().any(|attribute| attribute.path().is_ident(name))
}

fn has_factory(items: &[Item], model: &str) -> bool {
    items.iter().any(|item| {
        let Item::Struct(item) = item else { return false };
        item.attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("factory"))
            .any(|attribute| attribute.parse_args::<Ident>().is_ok_and(|name| name == model))
    })
}

/// Collects the paths, imported or written in full, that lead to HTTP.
struct HttpPaths(Vec<String>);

impl HttpPaths {
    fn consider(&mut self, segments: &[String]) {
        let into_http =
            matches!(segments, [root, module, ..] if ["crate", "laravel"].contains(&root.as_str()) && module == "http");
        if into_http || segments.iter().any(|segment| HTTP_NAMES.contains(&segment.as_str())) {
            self.0.push(segments.join("::"));
        }
    }

    fn walk(&mut self, tree: &UseTree, segments: &mut Vec<String>) {
        match tree {
            UseTree::Path(path) => {
                segments.push(path.ident.to_string());
                self.walk(&path.tree, segments);
                segments.pop();
            }
            UseTree::Name(name) => self.leaf(name.ident.to_string(), segments),
            UseTree::Rename(rename) => self.leaf(rename.ident.to_string(), segments),
            UseTree::Glob(_) => self.leaf("*".to_string(), segments),
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.walk(tree, segments);
                }
            }
        }
    }

    fn leaf(&mut self, name: String, segments: &mut Vec<String>) {
        segments.push(name);
        self.consider(segments);
        segments.pop();
    }
}

impl<'ast> Visit<'ast> for HttpPaths {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.walk(&item.tree, &mut Vec::new());
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments: Vec<String> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
        self.consider(&segments);
        visit::visit_path(self, path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(file: &str, source: &str) -> Vec<&'static str> {
        check(file, source)
            .into_iter()
            .map(|violation| violation.rule)
            .collect()
    }

    #[test]
    fn a_feature_that_reaches_into_http_is_refused() {
        for source in [
            "use crate::http::props::Toast;",
            "use laravel::{db, http::StatusCode};",
            "fn read(request: &Request) {}",
            "fn read() { laravel::http::redirect(); }",
        ] {
            assert_eq!(rules("src/features/notes/actions.rs", source), [NO_HTTP], "{source}");
        }
        assert!(rules("src/features/notes/actions.rs", "use laravel::db;").is_empty());
        assert!(rules("src/http/handlers/notes.rs", "use laravel::http::StatusCode;").is_empty());
    }

    #[test]
    fn a_type_outside_its_file_is_refused() {
        let action = "pub struct WriteNoteAction;";

        assert_eq!(rules("src/features/notes/mod.rs", action), [IN_ITS_FILE]);
        assert_eq!(rules("src/http/handlers/notes.rs", action), [IN_ITS_FILE]);
        assert!(rules("src/features/notes/actions.rs", action).is_empty());
        assert_eq!(
            rules("src/features/notes/actions.rs", "pub struct NoteListQuery;"),
            [IN_ITS_FILE]
        );
        assert_eq!(
            rules("src/http/notes.rs", "#[policy] impl NotePolicy {}"),
            [IN_ITS_FILE]
        );
    }

    #[test]
    fn a_model_without_a_factory_is_refused() {
        let model = "#[model(hooks)] pub struct Note { pub id: Uuid }";
        let factory = "#[factory(Note)] pub struct NoteFactory;";

        assert_eq!(rules("src/features/notes/models.rs", model), [HAS_FACTORY]);
        assert!(rules("src/features/notes/models.rs", &format!("{model} {factory}")).is_empty());
        assert!(rules("src/models/note.rs", &format!("{model} {factory}")).is_empty());
    }
}
