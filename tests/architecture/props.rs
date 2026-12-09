use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::{Attribute, ExprPath, Item, ItemFn, Meta, Path, Token, punctuated::Punctuated};

use crate::violation::Violation;

pub const EXPORTED: &str = "every props type deriving `TS` is exported by `typescript()`";

/// Checks the files of `src/http/props/` together: each `(file, source)` pair is one file. A
/// type that derives `TS` but is missing from `typescript()` never reaches the generated file,
/// and a page using it, or a type that refers to it, breaks.
pub fn check(files: &[(String, String)]) -> Vec<Violation> {
    let parsed: Vec<(&str, syn::File)> = files
        .iter()
        .filter_map(|(file, source)| Some((file.as_str(), syn::parse_file(source).ok()?)))
        .collect();

    let mut exported = BTreeSet::new();
    for (_, file) in &parsed {
        for item in &file.items {
            if let Item::Fn(function) = item
                && function.sig.ident == "typescript"
            {
                exported.extend(declared_types(function));
            }
        }
    }

    parsed
        .iter()
        .flat_map(|(file, parsed)| parsed.items.iter().map(move |item| (*file, item)))
        .filter_map(|(file, item)| {
            let (name, attrs) = match item {
                Item::Struct(item) => (item.ident.to_string(), &item.attrs),
                Item::Enum(item) => (item.ident.to_string(), &item.attrs),
                _ => return None,
            };
            (derives_ts(attrs) && !exported.contains(&name)).then(|| Violation {
                file: file.to_string(),
                item: name.clone(),
                rule: EXPORTED,
                fix: format!(
                    "add `{name}::decl(&config)` to `typescript()` in src/http/props/mod.rs, then run \
                     `laravel types:generate`; see .ai/rules/props.md"
                ),
            })
        })
        .collect()
}

fn derives_ts(attrs: &[Attribute]) -> bool {
    attrs.iter().filter(|attr| attr.path().is_ident("derive")).any(|attr| {
        let Meta::List(list) = &attr.meta else {
            return false;
        };
        list.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
            .is_ok_and(|paths| {
                paths
                    .iter()
                    .any(|path| path.segments.last().is_some_and(|s| s.ident == "TS"))
            })
    })
}

/// The types `typescript()` calls `decl` on: `Type::decl(..)` and `<Type as TS>::decl(..)`.
fn declared_types(function: &ItemFn) -> BTreeSet<String> {
    struct Declarations(BTreeSet<String>);

    impl<'ast> Visit<'ast> for Declarations {
        fn visit_expr_path(&mut self, expr: &'ast ExprPath) {
            let segments: Vec<_> = expr.path.segments.iter().collect();
            if segments.last().is_some_and(|segment| segment.ident == "decl") {
                let ty = match &expr.qself {
                    Some(qself) => match qself.ty.as_ref() {
                        syn::Type::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
                        _ => None,
                    },
                    None => segments.iter().rev().nth(1).map(|segment| segment.ident.to_string()),
                };
                self.0.extend(ty);
            }
            syn::visit::visit_expr_path(self, expr);
        }
    }

    let mut visitor = Declarations(BTreeSet::new());
    visitor.visit_item_fn(function);
    visitor.0
}
