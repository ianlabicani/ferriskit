---
paths:
    - 'tests/**'
    - '.ai/**'
---

# Enforcement

Each rule an agent could break is paired with the check that fails when it is broken. `laravel check` runs them all. Never delete, weaken, or skip a check to get a change through; a change to a check says why in its commit message (and, from M5, carries a `Weakens-check: <name> <reason>` trailer that `check:weakened` verifies).

| Rule | Check |
| --- | --- |
| An Action or Query has exactly one public method, `async fn handle` | `actions_and_queries_have_one_public_async_handle` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/` |
| A model hook runs inside its caller's transaction (framework behaviour FerrisKit relies on) | `tests/model_hooks.rs` |
| Code is formatted | `cargo fmt --check` in `check` |
| No clippy warnings | `cargo clippy --all-targets -- -D warnings` in `check` |
| Frontend types check and lint passes | `npm run types:check`, `npm run check` in `check` |
| Every props type deriving `TS` is exported by `typescript()` | `props_types_are_exported_to_typescript` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/props/` |
| `resources/js/types/generated.ts` matches the props structs | `typescript_types_are_up_to_date` in `tests/generated.rs` |
| `resources/js/routes/` matches the app's routes | `route_helpers_are_up_to_date` in `tests/generated.rs`; the generator's cases are unit tests in `src/http/route_helpers.rs` |
| No raw form or table elements outside `components/ui` | oxlint `react/forbid-elements` in `vite.config.ts`, proven by `scripts/lint-rules.test.mjs` on `resources/js/__lint_fixtures__/` |
| Pages at most 200 lines, other frontend files at most 400 | oxlint `max-lines` in `vite.config.ts`, proven the same way |
| Frontend logic behaves | `node --test` (`npm test`), the `frontend-tests` step of `check` |
| UI gates on server abilities; save disabled until dirty | Arrive in M3 with AccessControl's pages |
| Models are written only in a feature's `actions.rs` (factories exempt); a Query never writes; no bulk writes on a model anywhere; no `Actor::trusted` in `src/http/` | `models_are_written_only_through_actions` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/writes/` |
| Each AccessControl invariant | Its test in `tests/access_control/` (`invariants.rs`, `actions.rs`, `bootstrap.rs`), each shown failing before its rule existed |
| A super admin always remains | Property test `tests/access_control/last_super_admin.rs` (proptest) |
| A super admin remains under concurrent writes | `tests/access_control_concurrency.rs` (Postgres, real commits); fails without the row lock |
| A domain error maps to a field | `tests/access_control/errors.rs`; the HTTP response lands with M3 |
| Other secrets and rules kept to their places | Review only until the remaining checks in `docs/spec.md` section 4.9 land |
