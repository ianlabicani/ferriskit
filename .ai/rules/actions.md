---
paths:
    - 'src/features/*/actions.rs'
    - 'src/features/*/queries.rs'
---

# Actions

The canonical example is AccessControl: `src/features/access_control/actions.rs` (`SyncUserRolesAction` shows an actor, a transaction, and a locked guard).

## Represent one named use case

Each Action is one workflow named `{Verb}{Model}Action` in `src/features/{feature}/actions.rs`, with exactly one public method, `pub async fn handle(..)`. Helpers are private methods. A helper two Actions or Queries share goes on the model or in a private function of the feature module, never as a second public method another type calls. `pub(crate)` and `pub(super)` count as public. **Checked** by `actions_and_queries_have_one_public_async_handle` in `tests/architecture/`.

```rust
pub struct CreateRoleAction;

impl CreateRoleAction {
    pub async fn handle(&self, actor: &Actor, name: &str) -> Result<Role, AccessControlError> {
        // ...
    }
}
```

Queries follow the same shape (`{Model}ListQuery` / `{Model}Query` in `queries.rs`).

## Receive the acting user as a parameter

When an Action needs to know who is acting, its first parameter after `&self` is `actor: &Actor`. Domain code never takes a request, a session, or an `Authenticated` extractor. A handler receives `Actor` as an extractor, which requires an authenticated user; a console command, seeder, job, or test builds one with `Actor::trusted(user)`, which the write-path check refuses in `src/http/`. Rust has no ambient `request()`, so the type signature is the whole rule.

## Stay independent of HTTP

Accept the typed values and models the operation needs; never a request body type (`Valid<T>`), a `Request`, or a `Query<T>`. Return a model, a typed result, or the feature's error, never a `Redirect`, `Json`, or Inertia response.

## Enforce invariants independently of authorization

A rule about one model's own state is an `ensure_...()` method on the model, run from its `Hooks` impl (`#[model(hooks)]`), so it holds for every single-model write, quiet or not. A rule spanning several models, or about join rows (which have no hooks), stays in the Action. Return a variant of the feature's error enum, one variant per broken rule; never a validation error. The policy decides whether the actor may attempt the operation; the invariant decides whether it is valid.

## Own the transaction for multi-step writes

A single-model write opens no transaction of its own, and a hook runs inside whatever transaction its caller opened (`tests/model_hooks.rs`). So wrap writes that must commit or roll back together, and any guard that counts or locks rows, in one `db::transaction` inside the Action. Model events already wait for the commit; dispatch other side effects only after the transaction returns `Ok`.

## Write only here

Laravel Rust's model writes (`create!`, `update!`, `.delete()`, bulk `update!`/`delete`, `attach`/`detach`/`sync`/`toggle`) compile from any module (spike (a) in `docs/decisions.md`). Call them only from the feature's `actions.rs`, plus factories, seeders, and tests. Bulk writes (on a query or a factory, `T::upsert`, `T::insert`, `update_values`) skip hooks, so even an Action never uses them: load the models and write each one. **Checked** by `models_are_written_only_through_actions` in `tests/architecture/`; an exception goes in its `ALLOWED` list with the reason.

## Log an access change

An Action that changes who can do what, or a profile, ends with `tracing::info!` naming the change and its ids. `record_channel` puts where it came from (`web`, `api`, `mcp`) on every line, so an Action never asks.

## Run only the reads the write needs

An Action may run the queries its own write needs, such as loading the record it is about to change. Reuse a Query from an Action only when the response needs the same read.
