---
paths:
    - 'tests/**'
    - '.ai/**'
---

# Enforcement

Each rule an agent could break is paired with the check that fails when it is broken. `laravel shipkit:check` runs them all. Never delete, weaken, or skip a check to get a change through; a change to a check says why in its commit message (and, from M5, carries a `Weakens-check: <name> <reason>` trailer that `shipkit:checks` verifies).

| Rule | Check |
| --- | --- |
| An Action or Query has exactly one public method, `async fn handle` | `actions_and_queries_have_one_public_async_handle` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/` |
| A model hook runs inside its caller's transaction (framework behaviour ShipKit relies on) | `tests/shipkit/hooks.rs` |
| Code is formatted | `cargo fmt --check` in `shipkit:check` |
| No clippy warnings | `cargo clippy --all-targets -- -D warnings` in `shipkit:check` |
| Frontend types check and lint passes | `npm run types:check`, `npm run check` in `shipkit:check` |
| Writes, rules, and secrets are kept to their places | Review only until the checks in `docs/shipkit/spec.md` section 4.9 land |
