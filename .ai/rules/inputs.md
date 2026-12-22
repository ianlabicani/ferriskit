---
paths:
    - 'src/http/handlers/**'
---

# Inputs

## Validate in a typed input; read it last

A body is a `#[laravel::input]` struct read with `Valid<T>`, the handler's last argument. A query string is a `#[laravel::query]` struct read with `Query<T>`. Both live beside the handler that reads them.

- Mark a body `#[validate(authenticated)]` when its route is signed-in only; authorization still happens in the handler, by policy.
- Name uniqueness with the column: `unique(Role::name)`, and `unique(Role::name, ignore = route("role"))` on update.
- A list that replaces a set (`permissions`, `roles`) is `#[validate(present, bail, max_items(..), distinct, each(exists(Model::id)))]`. `present` makes a missing list an error while allowing an empty one: a client that forgot the field must not clear the set.
- The default middleware trims strings and turns blank ones into `null`; don't trim again.

## Query filters are lenient

A `#[laravel::query]` field with a fallback drops a value that doesn't decode or fails its rule, and the page still loads (Laravel Rust `requests.md`, "Query strings"). Cap a search at `max_length(100)`. Don't expect `?role=abc` to be refused; `user_pages::a_role_filter_that_is_not_a_number_is_dropped` pins this.

## Never let input decide who acts or who owns

The actor comes from `Actor`, never from a field. An Action sets an owner from the actor it is given.

## Validate every upload's type and size

An upload's input checks the file's type and size (Laravel Rust `validation.md`), with the same limits the page's `FileDropzone` states. The browser's check only saves the user a wasted upload; anyone can skip it.
