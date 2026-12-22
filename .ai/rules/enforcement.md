---
paths:
    - 'tests/**'
    - '.ai/**'
---

# Enforcement

Each rule an agent could break is paired with the check that fails when it is broken. `laravel check` runs them all. Never delete, weaken, or skip a check to get a change through; a commit that weakens one says why in a `Weakens-check: <file or test name> <reason>` trailer. `laravel check:weakened <from>..<to>`, run by `ship` and by CI, refuses it otherwise. It protects every file, folder, and test function named in this table, as the table stood before the change.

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
| UI gates on server abilities | `permissionNames` in `scripts/frontend-rules.mjs`, proven by `scripts/frontend-rules.test.mjs`; the abilities themselves are pinned by each page's props snapshot in `tests/access_control/snapshots/` |
| Colours come from the theme; no gradient text; no `transition-all` | `offTheme` in `scripts/frontend-rules.mjs`, run on the app and proven on snippets by `scripts/frontend-rules.test.mjs` (`npm test`) |
| Theme text is readable (4.5:1) and focus rings visible (3:1), light and dark | `contrastViolations`, proven the same way |
| Errors on the page use `text-destructive`; text on `bg-destructive` uses `text-destructive-foreground` | `destructivePairs`, run on the primitives as well, proven the same way |
| A named text control is tied to its error | `unlinkedFields`, proven the same way |
| Files are picked with `FileDropzone` | `bareFileInputs`, proven the same way |
| An edit form's save waits for a change; a changed form asks before it is lost | `submitsUnchanged`, `losesChanges`, proven the same way |
| Models are written only in a feature's `actions.rs` (factories exempt); a Query never writes; no bulk writes on a model anywhere; no `Actor::trusted` in `src/http/` | `models_are_written_only_through_actions` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/writes/` |
| A feature's types sit in their own files, every model has a factory, and no feature knows HTTP | `features_are_laid_out_by_kind_and_know_no_http` in `tests/architecture/main.rs`, proven in `tests/architecture/layout.rs`; `ALLOWED_HTTP` lists the one extractor |
| Every API route that changes something is throttled | `every_api_route_that_changes_something_is_throttled` in `tests/api_routes.rs` |
| An API handler binds no model | `api_handlers_bind_no_models` in `tests/architecture/main.rs`, proven in `delivery_fixtures.rs` |
| An MCP tool authorizes first, a consequential one waits for its confirmation, a public one only reads | The `Tool` trait and `Registered::public` (compile errors); `tests/mcp/` |
| An app's code and refresh token work once, for that app alone, and a used one disconnects it | `tests/connected_apps/exchanging.rs`, `tests/connected_apps_concurrency.rs` |
| An app is answered only at a trusted address, and a mistyped `TRUSTED_APPS` stops the app from starting | `tests/connected_apps/clients.rs`, `tests/connected_apps/authorizing.rs` |
| A user is sent on only to an address the app registered | `tests/connected_apps/authorizing.rs`, the unit tests of `RedirectUri` |
| An MCP resource or prompt authorizes first, and its refusal does not say whether a record exists | The `Resource` and `Prompt` traits (compile errors); `tests/mcp/resources.rs`, `tests/mcp/prompts.rs` |
| No MCP tool changes who may do what | `no_mcp_tool_calls_an_action_that_grants` in `tests/architecture/main.rs`; `no_tool_changes_who_may_do_what` in `tests/mcp/tools.rs` |
| An MCP result matches its output schema | `ok` in `tests/mcp/support.rs` |
| A change is logged with the channel it came through | `tests/mcp/logging.rs` |
| Each page answers only on its own domain when the domains are split | `tests/domains.rs` |
| Every page opens on a phone in both themes, with no script error, sideways scroll, request to another site, or accessibility problem a browser can see | `tests/browser/pages.test.mjs`, with `accessibility.mjs` (`npm run test:browser`, its own CI job) |
| Every model is keyed by a UUID | `models_are_keyed_by_uuid` in `tests/architecture/main.rs`, proven in `tests/architecture/models.rs` |
| Each AccessControl invariant | Its test in `tests/access_control/` (`invariants.rs`, `actions.rs`, `bootstrap.rs`), each shown failing before its rule existed |
| A super admin always remains | Property test `tests/access_control/last_super_admin.rs` (proptest) |
| A super admin remains under concurrent writes | `tests/access_control_concurrency.rs` (Postgres, real commits); fails without the row lock |
| A domain error maps to a field | `tests/access_control/errors.rs`; over HTTP, `role_pages.rs` (redirect back with the field, 422 JSON) |
| A handler authorizes before it calls an Action or Query, and calls at most one | `handlers_authorize_then_call_one_use_case` in `tests/architecture/main.rs`, proven on fixtures in `tests/architecture/fixtures/delivery/` (`delivery_fixtures.rs`); guest handlers only through `ALLOWED_WITHOUT_AUTHORIZE`, proven on `tests/architecture/fixtures/delivery/handlers_guest.rs` |
| An `index` handler sends `PaginationProps` | the same check |
| A policy decides by permission, never by role name (`Role::name`, `SUPER_ADMIN`, string literals) | `policies_decide_by_permission`, proven on fixtures in `tests/architecture/fixtures/delivery/` (`delivery_fixtures.rs`) |
| Props and API resources hold no model and no field named like a secret (`password`, `token`, `secret`, `remember`) | `props_hold_no_models_or_secrets`, with exceptions only through `ALLOWED_SECRETS`, proven on fixtures in `tests/architecture/fixtures/delivery/` (`delivery_fixtures.rs`) |
| Every `DomainError` is rendered with `domain_error::<T>` in `src/app.rs` | `domain_errors_are_rendered`, proven on fixtures in `tests/architecture/fixtures/delivery/` (`delivery_fixtures.rs`) |
| A feature's rule file names every Action, Query, and error variant | `feature_rule_files_are_complete`, proven on fixtures in `tests/architecture/fixtures/delivery/` (`delivery_fixtures.rs`) |
| Every response carries the browser security headers; production adds HSTS and a strong password rule | `tests/production.rs` |
| No lazy-loaded relationship (an N+1 query) | The framework: relationships load only through `with` (`docs/model-relationships.md`) |
| A check is not deleted, thinned, or skipped without a reason | `check:weakened`, proven in `tests/workflow/weakened.rs` |
| A hand-back leads with what the user can check | `laravel ship` ends by asking for it (`tests/workflow/ship.rs`); that it is written, and true, is left to review |
| A change a revert could not undo is confirmed with the user before it ships | `laravel ship` warns about a migration that drops, renames, or changes a column (`tests/workflow/ship.rs`); asking is left to review |
| Worktrees of one clone ship one at a time | The lock in `src/console/ship_lock.rs`, proven in `tests/workflow/ship.rs` |
| A worktree is set up apart from the main checkout, and removed only when no work is lost | `laravel worktree`, proven in `tests/worktree.rs`; that a session uses one is left to review |
| Nothing red, uncommitted, or conflicting is pushed; every push is reviewed | `laravel ship`, proven in `tests/workflow/ship.rs` and `tests/workflow/review.rs` |
| A flag starts off, is named for its function, and is tested | `flags_start_off_and_are_tested` in `tests/architecture/main.rs`, proven in `tests/architecture/flags.rs`; the switching itself in `tests/flags.rs` |
| A test without `refresh_database` never reaches the database in `.env` | `a_test_without_its_own_database_reaches_none` in `tests/production.rs` |
| Routes and page folders are named for the resource, not the audience | `tests/audience_naming.rs` |
| A foreign key cascades only with a recorded reason | `cascades_have_a_recorded_reason` in `tests/architecture/main.rs`, proven in `tests/architecture/migrations.rs` |
| Every sub-agent pins a model and an effort in its range | `tests/agent_docs.rs` |
| Agent guidance names only paths and checks that exist; every rule file is indexed; every skill is listed | `tests/agent_docs.rs` |
| Other secrets and rules kept to their places | Review only until the remaining checks in `docs/spec.md` section 4.9 land |
