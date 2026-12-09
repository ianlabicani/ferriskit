use syn::{ImplItem, Item, Type, Visibility};

use crate::violation::Violation;

pub const ONE_PUBLIC_METHOD: &str = "an Action or Query has exactly one public method, `handle`";
pub const ASYNC_HANDLE: &str = "an Action's or Query's `handle` is `async`";

const RULE_FILE: &str = ".ai/rules/actions.md";

/// Checks every `*Action` and `*Query` struct in a file: its inherent impls in that file expose
/// exactly one public method, `async fn handle`. Restricted visibility such as `pub(crate)` counts
/// as public, because other modules can still call it.
pub fn check(file: &str, source: &str) -> Vec<Violation> {
    let parsed = match syn::parse_file(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return vec![Violation {
                file: file.to_string(),
                item: "file".to_string(),
                rule: "the file parses",
                fix: error.to_string(),
            }];
        }
    };

    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(item) if is_use_case(&item.ident.to_string()) => Some(item.ident.to_string()),
            _ => None,
        })
        .filter_map(|name| check_use_case(file, &name, &parsed.items))
        .collect()
}

fn is_use_case(name: &str) -> bool {
    name.ends_with("Action") || name.ends_with("Query")
}

fn check_use_case(file: &str, name: &str, items: &[Item]) -> Option<Violation> {
    let public: Vec<_> = items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(block) if block.trait_.is_none() && is_type(&block.self_ty, name) => Some(block),
            _ => None,
        })
        .flat_map(|block| &block.items)
        .filter_map(|item| match item {
            ImplItem::Fn(method) if !matches!(method.vis, Visibility::Inherited) => Some(method),
            _ => None,
        })
        .collect();

    let violation = |rule, fix: String| Violation {
        file: file.to_string(),
        item: name.to_string(),
        rule,
        fix,
    };

    match public.as_slice() {
        [method] if method.sig.ident == "handle" => method.sig.asyncness.is_none().then(|| {
            violation(
                ASYNC_HANDLE,
                format!("declare it `pub async fn handle(..)`; see {RULE_FILE}"),
            )
        }),
        _ => {
            let found: Vec<String> = public.iter().map(|method| method.sig.ident.to_string()).collect();
            Some(violation(
                ONE_PUBLIC_METHOD,
                format!(
                    "found public [{}]; keep one `pub async fn handle(..)`, make helpers private, and \
                     move a second use case into its own Action or Query; see {RULE_FILE}",
                    found.join(", ")
                ),
            ))
        }
    }
}

fn is_type(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == name))
}
