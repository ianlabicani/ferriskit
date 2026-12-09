use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, ImplItemFn, ItemFn, ItemImpl, Macro};

use crate::violation::Violation;

pub const WRITES_IN_ACTIONS: &str = "a model is written only in its feature's actions.rs";
pub const QUERIES_READ: &str = "a Query only reads";
pub const NO_BULK_WRITES: &str = "bulk writes skip model hooks, so no code uses them on a model";
pub const NO_TRUSTED_ACTOR: &str = "delivery code takes the `Actor` extractor, never `Actor::trusted`";

/// Writes that are allowed outside the rules above, each with the reason. Keep it short.
const ALLOWED: &[(&str, &str, &str)] = &[];

/// Single-model and join-row writes: allowed in an Action, refused elsewhere.
const WRITES: [&str; 7] = [
    "delete",
    "update",
    "attach",
    "detach",
    "sync",
    "toggle",
    "update_join_row",
];
/// Model and query `.delete()` take no arguments; `route.delete(uri, handler)` registers a route.
fn is_write_call(method: &str, call: &ExprMethodCall) -> bool {
    method != "delete" || call.args.is_empty()
}
/// Writes that skip hooks when made on a query or a factory.
const BULK: [&str; 5] = ["delete", "update", "insert", "upsert", "update_values"];
/// Associated functions that write many rows at once (`Role::upsert(..)`).
const BULK_FUNCTIONS: [&str; 3] = ["insert", "upsert", "update_values"];

/// Checks one file of `src/`, given its path relative to the crate root.
pub fn check(file: &str, source: &str) -> Vec<Violation> {
    let Ok(parsed) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut visitor = Writes {
        file,
        in_action_file: file.starts_with("src/features/") && file.ends_with("/actions.rs"),
        in_query_file: file.ends_with("/queries.rs"),
        in_http: file.starts_with("src/http/"),
        in_factory: false,
        function: String::new(),
        violations: Vec::new(),
    };
    visitor.visit_file(&parsed);
    visitor
        .violations
        .into_iter()
        .filter(|violation| {
            !ALLOWED
                .iter()
                .any(|(allowed_file, item, _)| *allowed_file == violation.file && *item == violation.item)
        })
        .collect()
}

struct Writes<'a> {
    file: &'a str,
    in_action_file: bool,
    in_query_file: bool,
    in_http: bool,
    in_factory: bool,
    function: String,
    violations: Vec<Violation>,
}

impl Writes<'_> {
    fn refuse(&mut self, call: &str, rule: &'static str, fix: &str) {
        self.violations.push(Violation {
            file: self.file.to_string(),
            item: format!("{}: {call}", self.function),
            rule,
            fix: fix.to_string(),
        });
    }

    fn refuse_write(&mut self, call: &str) {
        if self.in_action_file || self.in_factory {
            return;
        }
        let (rule, fix) = if self.in_query_file {
            (
                QUERIES_READ,
                "a Query never writes: do the write in an Action and have the caller run both; see \
                 .ai/rules/queries.md",
            )
        } else {
            (
                WRITES_IN_ACTIONS,
                "move the write into an Action in src/features/{feature}/actions.rs and call that; see \
                 .ai/rules/actions.md and src/features/access_control/actions.rs",
            )
        };
        self.refuse(call, rule, fix);
    }

    fn refuse_bulk(&mut self, call: &str) {
        self.refuse(
            call,
            NO_BULK_WRITES,
            "load the models and write each one inside the Action's transaction, so its hooks run; \
             or add an entry with the reason to ALLOWED in tests/architecture/writes.rs; see .ai/rules/actions.md",
        );
    }
}

impl<'ast> Visit<'ast> for Writes<'_> {
    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        let factory = type_name(&item.self_ty).is_some_and(|name| name.ends_with("Factory"));
        let outer = std::mem::replace(&mut self.in_factory, factory);
        visit::visit_item_impl(self, item);
        self.in_factory = outer;
    }

    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        let outer = std::mem::replace(&mut self.function, item.sig.ident.to_string());
        visit::visit_item_fn(self, item);
        self.function = outer;
    }

    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        let outer = std::mem::replace(&mut self.function, item.sig.ident.to_string());
        visit::visit_impl_item_fn(self, item);
        self.function = outer;
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        let name = mac.path.segments.last().map(|segment| segment.ident.to_string());
        match name.as_deref() {
            Some("update") if macro_targets_query(mac) => self.refuse_bulk("update! on a query"),
            Some(name @ ("create" | "update")) => self.refuse_write(&format!("{name}!")),
            _ => {}
        }
        visit::visit_macro(self, mac);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let method = call.method.to_string();
        if is_write_call(&method, call) {
            if BULK.contains(&method.as_str()) && builds_on_query(&call.receiver) {
                self.refuse_bulk(&format!(".{method}() on a query"));
            } else if WRITES.contains(&method.as_str()) {
                self.refuse_write(&format!(".{method}()"));
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(path) = call.func.as_ref() {
            let segments: Vec<String> = path
                .path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect();
            if let [.., ty, function] = segments.as_slice() {
                let is_type = ty.starts_with(|c: char| c.is_ascii_uppercase());
                if is_type && BULK_FUNCTIONS.contains(&function.as_str()) {
                    self.refuse_bulk(&format!("{ty}::{function}"));
                }
                if self.in_http && ty == "Actor" && function == "trusted" {
                    self.refuse(
                        "Actor::trusted",
                        NO_TRUSTED_ACTOR,
                        "take `actor: Actor` as a handler argument; see .ai/rules/actions.md",
                    );
                }
            }
        }
        visit::visit_expr_call(self, call);
    }
}

/// Whether a method's receiver is a query or factory builder (`Role::query().filter(..)`), not a
/// model loaded from one: a chain of method calls back to `T::query()` or `T::factory()`, with no
/// `.await` in between.
fn builds_on_query(receiver: &Expr) -> bool {
    match receiver {
        Expr::MethodCall(call) => builds_on_query(&call.receiver),
        Expr::Paren(paren) => builds_on_query(&paren.expr),
        Expr::Call(call) => matches!(
            call.func.as_ref(),
            Expr::Path(path) if path.path.segments.last().is_some_and(|s| s.ident == "query" || s.ident == "factory")
        ),
        _ => false,
    }
}

/// `update!(Role::query().filter(..) { .. })`: the target before the braces calls `query`.
fn macro_targets_query(mac: &Macro) -> bool {
    let tokens = mac.tokens.to_string();
    let target = tokens.split('{').next().unwrap_or_default();
    target
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|word| word == "query")
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
        _ => None,
    }
}
