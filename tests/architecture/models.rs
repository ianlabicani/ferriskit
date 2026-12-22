//! Every model is keyed by a UUID: a counting id in a URL lets anyone count records and guess
//! their neighbours. See `.ai/rules/domain.md`.

use syn::{Fields, Item, ItemStruct};

use crate::violation::Violation;

pub fn check(file: &str, source: &str) -> Vec<Violation> {
    let parsed = syn::parse_file(source).unwrap_or_else(|error| panic!("{file}: {error}"));
    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(item) if is_model(item) && !has_uuid_key(item) => Some(Violation {
                file: file.to_string(),
                item: item.ident.to_string(),
                rule: "is not keyed by a UUID, so its URLs can be counted and guessed",
                fix: "declare `pub id: Uuid` (laravel::str::Uuid) and `table.uuid(\"id\").primary()` in its migration; see .ai/rules/domain.md".to_string(),
            }),
            _ => None,
        })
        .collect()
}

fn is_model(item: &ItemStruct) -> bool {
    item.attrs.iter().any(|attr| attr.path().is_ident("model"))
}

fn has_uuid_key(item: &ItemStruct) -> bool {
    let Fields::Named(fields) = &item.fields else {
        return false;
    };
    fields
        .named
        .iter()
        .filter(|field| field.ident.as_ref().is_some_and(|ident| ident == "id"))
        .any(|field| match &field.ty {
            syn::Type::Path(ty) => ty.path.segments.last().is_some_and(|segment| segment.ident == "Uuid"),
            _ => false,
        })
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn a_counting_key_is_refused_and_a_uuid_key_passes() {
        let counting = "#[model(hooks)] pub struct Post { pub id: u64 }";
        let uuid = "#[model] pub struct Post { pub id: Uuid }";
        let other = "pub struct NotAModel { pub id: u64 }";

        assert_eq!(check("post.rs", counting).len(), 1);
        assert!(check("post.rs", uuid).is_empty());
        assert!(check("post.rs", other).is_empty());
    }
}
