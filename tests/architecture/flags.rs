//! A flag lives in `src/flags.rs`, starts off until it is released, and is tested on and off.
//! See `.ai/rules/flags.md`.

use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprCall, ItemFn, Lit};

use crate::violation::Violation;

const HOME: &str = "src/flags.rs";
/// Holds which flags are on for everyone, so it is not a flag itself.
const STATE: &str = "released_flags";

/// `tests` is the source of every test, where a flag must be named.
pub fn check(file: &str, source: &str, tests: &str) -> Vec<Violation> {
    let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
    let mut violations = Vec::new();
    for item in &parsed.items {
        let syn::Item::Fn(item) = item else { continue };
        let Some(attribute) = item.attrs.iter().find(|attr| attr.path().is_ident("flag")) else {
            continue;
        };
        if item.sig.ident == STATE {
            continue;
        }
        let mut violate = |rule, fix: String| {
            violations.push(Violation {
                file: file.to_string(),
                item: item.sig.ident.to_string(),
                rule,
                fix,
            });
        };

        if file != HOME {
            violate("is a flag declared outside src/flags.rs", format!("move it to {HOME}"));
        }
        let name = stored_name(attribute).unwrap_or_default();
        let kebab = item.sig.ident.to_string().replace('_', "-");
        if name != kebab {
            violate(
                "has no kebab-case name matching its function",
                format!("declare it as #[flag(name = \"{kebab}\")]"),
            );
        }
        if !asks_for_release(item, &kebab) {
            violate(
                "does not start off until it is released",
                format!("answer `is_released(\"{kebab}\").await`, so `laravel flag` can switch it"),
            );
        }
        if !tests.contains(&format!("flags::{}", item.sig.ident)) {
            violate(
                "is named by no test",
                format!(
                    "test the work with flags::{} on, and what users have today with it off",
                    item.sig.ident
                ),
            );
        }
    }

    violations
}

fn stored_name(attribute: &Attribute) -> Option<String> {
    let argument: syn::MetaNameValue = attribute.parse_args().ok()?;
    match argument.value {
        Expr::Lit(literal) if argument.path.is_ident("name") => match literal.lit {
            Lit::Str(name) => Some(name.value()),
            _ => None,
        },
        _ => None,
    }
}

/// Finds a call `is_released("<name>")`.
struct ReleaseCall<'a> {
    name: &'a str,
    found: bool,
}

impl<'ast> Visit<'ast> for ReleaseCall<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(function) = call.func.as_ref()
            && function
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "is_released")
            && let Some(Expr::Lit(argument)) = call.args.first()
            && let Lit::Str(name) = &argument.lit
        {
            self.found |= name.value() == self.name;
        }
        visit::visit_expr_call(self, call);
    }
}

fn asks_for_release(item: &ItemFn, name: &str) -> bool {
    let mut call = ReleaseCall { name, found: false };
    call.visit_item_fn(item);

    call.found
}

#[cfg(test)]
mod tests {
    use super::{HOME, check};

    const FLAG: &str = r#"
        #[flag(name = "released")]
        pub fn released_flags() -> Option<Vec<String>> { None }
        #[flag(name = "new-checkout")]
        pub async fn new_checkout(_user: Option<&User>) -> laravel::Result<bool> { is_released("new-checkout").await }
    "#;
    const TEST: &str = "user.features().activate(flags::new_checkout)";

    fn rules(file: &str, source: &str, tests: &str) -> Vec<&'static str> {
        check(file, source, tests)
            .into_iter()
            .map(|violation| violation.rule)
            .collect()
    }

    #[test]
    fn a_released_and_tested_flag_passes() {
        assert!(rules(HOME, FLAG, TEST).is_empty());
    }

    #[test]
    fn a_misplaced_misnamed_always_on_or_untested_flag_is_refused() {
        assert_eq!(
            rules("src/app.rs", FLAG, TEST),
            ["is a flag declared outside src/flags.rs"]
        );
        assert_eq!(rules(HOME, FLAG, ""), ["is named by no test"]);
        assert_eq!(
            rules(HOME, &FLAG.replace("#[flag(name = \"new-checkout\")]", "#[flag]"), TEST),
            ["has no kebab-case name matching its function"]
        );
        assert_eq!(
            rules(
                HOME,
                &FLAG.replace("is_released(\"new-checkout\").await", "Ok(true)"),
                TEST
            ),
            ["does not start off until it is released"]
        );
    }
}
