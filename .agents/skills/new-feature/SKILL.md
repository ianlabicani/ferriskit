---
name: new-feature
description: Create a new feature with its own module, Actions, Queries, and rule file. Use when work introduces its own business vocabulary or invariants, such as billing, catalog, or teams, rather than extending an existing feature.
---

# New feature

A feature earns its own module when it has its own vocabulary and its own invariants. Work that only adds behaviour to roles, permissions, or a user's own account belongs in that existing feature; check `src/features/` first.

If the work has no agreed plan or ticket yet, follow "Before building a feature" in `AGENTS.md` before the steps below. Copy the shape of real code, not an invented one: AccessControl (`.ai/rules/features/access-control.md`) is the canonical feature.

## Steps

1. **Scaffold.** `laravel make:feature {Name}` creates the module, its test folder, its rule file, and its index row. Done when `cargo nextest run --test architecture` passes.
2. **Model the language.** Load `domain-modeling` and fill in the rule file's Vocabulary with the user. Done when every term the first slice needs has a one-line definition.
3. **Build the first slice, test first.** In this order, reading the rule file `.ai/rules/index.md` maps to each path:
    - the migration (`laravel make:migration`), then `models.rs` with the model, its hooks, and its factory;
    - `errors.rs`, one variant per broken rule, rendered by `domain_error::<T>` in `src/app.rs`;
    - `policies.rs`, and the feature's permissions in its own seeder;
    - `laravel make:action {Name} <Verb><Model>` for each write and `laravel make:query {Name} <Model>List` for each read; write the failing test it leaves before the body;
    - the handler module, its input, its props (`laravel types:generate`), its route (`laravel routes:generate`), and its page.
4. **Guard each invariant** where no caller can skip it: a rule on one model in its hooks, a rule on a relationship or several models in the Action, inside its transaction, with the row locks it needs. Each gets a variant, a row in the rule file, and a test shown failing without it. A foreign key cascades only when the parent's own hook already checked the rule (`.ai/rules/domain.md`).
5. **Verify.** `laravel check` passes with no check weakened, then `verify-app` for the pages. Then commit and ship (`.ai/rules/branches.md`).
