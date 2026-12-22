---
paths:
    - 'src/features/**'
    - 'src/models/**'
    - 'src/errors.rs'
---

# Models and invariants

The canonical example is AccessControl (`.ai/rules/features/access-control.md`).

## Lay a feature out by kind

A feature is a module `src/features/{feature}/`: `models.rs` (models, their factories and hooks), `actions.rs`, `queries.rs`, `errors.rs`, and `mod.rs` re-exporting its public surface. Nothing in a feature depends on `src/http/`, a request, or a session. **Checked** by `features_are_laid_out_by_kind_and_know_no_http`. Start one with `laravel make:feature Billing`, then `laravel make:action Billing SendInvoice` and `laravel make:query Billing InvoiceList`: each adds the type, its export, its line in the feature's rule file, and a test that fails until you write it.

## Report each broken rule as its own error variant

One error enum per feature, deriving `thiserror::Error` and `Status`, with one variant per rule named for the rule (`RoleIsInUse`), each `#[status(422)]`. It implements `DomainError` (`src/errors.rs`), whose `field()` names the input field the user should change and whose `invalid_input()` turns it into a validation error on that field. Never return a validation error, or a plain `laravel::Error::msg`, for a broken business rule.

## Key every model by UUID

A model declares `pub id: Uuid` (`laravel::str::Uuid`; `create!` fills in a time-ordered version 7) and is keyed as `.ai/rules/migrations.md` describes. Ids arrive typed as `Uuid` in route bindings, inputs, and query structs, so a malformed one is a 404 or a validation error and never reaches Postgres. A UUID hides a record; it does not protect it, so its policy still decides who may open it. **Checked** by `models_are_keyed_by_uuid`.

## Guard a model's own state in its hooks

Mark the model `#[model(hooks)]` and enforce its own rules in `impl Hooks`: `creating` (via the `Draft`), `updating` (via `Changes`), and `deleting`. Hooks run for every single-model write, quiet or not. They do not run for bulk writes or join-row writes, so:

- bulk writes on a model are refused everywhere by the write-path check (`.ai/rules/actions.md`);
- a rule about join rows lives in the Action that writes them, inside its transaction.

No repositories, entities, or ports: the model and its hooks are the domain.

## Lock what you count

A guard that counts what remains, such as "the last super admin", locks one row every competing write must also lock, then counts: `ensure_super_admin_remains_without` locks the `super-admin` role row with `lock_for_update()`. Postgres reads with a new snapshot for each statement, so a waiting writer counts what the first one committed. The lock holds only inside a transaction, so every caller of such a guard runs in one (`db::transaction`).

Prove it with a test that races two committed transactions (`tests/access_control_concurrency.rs`): `#[laravel::test]` cannot, because it runs in one uncommitted transaction. Check once that removing the lock makes the test fail.

## Cascade only from a delete that checked its rules

A database cascade deletes rows without running their hooks. A foreign key may cascade only when the parent's own `deleting` hook already enforces what the child rows protect. For example, a role or permission can be deleted only when unused, and deleting a user runs the last-super-admin guard, so their join rows may cascade.

## Keep the feature rule file current

Each feature has `.ai/rules/features/{feature}.md` listing its vocabulary, invariants (with where each is enforced), Actions, and Queries. Update it in the same change.
