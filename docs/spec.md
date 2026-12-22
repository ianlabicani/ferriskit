# FerrisKit: specification

> Facts about Laravel Rust were verified on 2026-12-08 against `laravel-rust` 0.2 (framework commit `eb0a7ab`) and the `laravel/rust` starter, rechecked on 2026-12-09 against the installed 0.2.0 crate, and rechecked again after the upgrades to 0.3.0 the same day and to 0.4.0 on 2026-12-22 (decisions.md). Where something was not verified, this document says so. Never assume a Laravel Rust API from Laravel PHP: read the installed framework docs (`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints where they are). Decisions made since the first draft are logged in [decisions.md](decisions.md); this document is kept in step with them.

## 1. What FerrisKit is, and why a Rust version

FerrisKit is a Laravel starter kit (PHP, Inertia React) shaped so coding agents can work in it unsupervised and be trusted. Its idea: **the codebase is the agent's memory, so every pattern has one canonical example, and every rule an agent could break is enforced by a check that fails, not by prose.** On top of standard Laravel it adds:

- **Writes go through Actions, reads through Queries.** One named use case per type, one public `handle()`, shared by web, API, MCP tools, and jobs.
- **Invariants hold for every caller.** Business rules live on the model and run on every create, save, and delete, even with model events silenced; bulk writes that would skip them are refused.
- **Authorization is separate from invariants.** A policy decides whether this actor may try; an invariant decides whether the operation is valid at all. Each broken rule is a named error.
- **The acting user is explicit** (`actor`), never read from ambient request state.
- **Typed payloads.** Inertia props are typed structs; the TypeScript types are generated from them, never hand-written; every exposed field is listed, and secrets never leave.
- **An agent workflow:** skills (`to-spec`, `to-tickets`, `implement`, `review-diff`, …), path-scoped rule files, trunk-based development with `ship` (rebase, run every check, push only when green, then review), a non-blocking review that files findings as `review` issues, and a gate that refuses a weakened check.

The PHP kit is at <https://github.com/shipwithian/shipkit>, with a local checkout at `/Users/ianlabicani/Desktop/DEV/REPOS/OPEN-SOURCE/shipkit` (read-only reference from this project). It stays the product until Laravel Rust reaches 1.0.

**Why Rust.** The compiler is a reviewer that never tires, and many of FerrisKit's PHP checks (which scan source text with regexes, and have holes) can become things the compiler refuses outright. The goal is a structure in which the mistakes cannot be written, plus a fast, quiet loop around the compiler.

**The plan.** Build FerrisKit alongside Laravel Rust's betas, so that when Laravel Rust 1.0 ships, the conventions, the trust layer, and a canonical feature are ready. Until then FerrisKit is **0.x and not for production apps**; it owes no backward compatibility.

**Shape: FerrisKit is the app.** Like Laravel's PHP starter kits, you start a project from this repository and own every file. There is no package, no kit namespace inside the app (commands, tests, and docs sit where the starter puts its own), and no install or update command. Apps built from FerrisKit take later kit changes by hand, from its changelog.

## 2. Principles for every decision

1. **Prefer a compile error to a check, and a check to a rule.** Types and module privacy first; a `syn`-based check for what types cannot express; prose only for judgement.
2. **One canonical example per pattern.** Agents copy what they see. AccessControl is the example every rule points to.
3. **Every error says how to fix it**, naming the rule file and the canonical example.
4. **Fast, compact feedback.** One command for the full check; compact machine-readable output.
5. **Build on Laravel Rust, never around it.** Use its hooks, policies, validation, factories, and testing. Where FerrisKit deviates from Laravel Rust's conventions (4.1), say so and why, in the rule file.
6. **Do not build what upstream is about to ship** (section 8).
7. **Add no dependency without the user's approval.**

## 3. Laravel Rust today: verified facts that shape the design

Sources: framework source <https://github.com/laravel/rust-framework> and its `docs/`; the installed crates under `~/.cargo/registry/src/*/laravel-rust-*-0.4.0`.

**Model writes and invariants**

- `#[model(hooks)]` plus `impl Hooks` gives `creating(&mut Draft<Self>)`, `updating(&mut self, &Changes<Self>)`, and `deleting(&self)`. A hook may change pending values or return an error to abort the write.
- `quietly()`, `delete_quietly()`, and `model::without_events` mute **events only; hooks still run**.
- **Bulk writes skip hooks and events:** `update!`/`update`/`delete` on a query, `insert`, `upsert`, `update_values`. There is no switch to refuse them.
- **Join-row (many-to-many) writes have no hooks:** `attach`, `detach`, `sync`, `toggle`, `update_join_row`.
- Model events (`Created<M>`, `Updated<M>`, `Deleted<M>`) are dispatched after single-model writes and, inside a transaction, wait for commit and are skipped on rollback.
- Pessimistic locking: `lock_for_update()`, `skip_locked()`; `transaction_with_attempts` retries deadlocks. SQLite has no row locks.
- **Hooks and transactions** (source, 0.2.0): the hook runs immediately before the write on the same connection (`model/create.rs` `CreateBuilder::run`, `model/update.rs` `write_changes`, `model/write.rs` `delete`). A single-model write opens no transaction of its own (only a create that writes related rows does), so a hook joins the caller's transaction. Pinned by `tests/model_hooks.rs`.

**HTTP, API, frontend**

- `src/routes/web.rs` (session, CSRF) and `src/routes/api.rs` (stateless, `/api` prefix).
- Input is a typed struct with validation rules; API routes get `422` with `message` and `errors`.
- Responses: `Json<T: Serialize>`. **No API Resources**: the response struct is the contract. Password hashes and `Encrypted<T>` do not implement `Serialize`.
- Inertia with React, TypeScript, Tailwind, Vite Plus. **The starter types page props by hand.** No TypeScript type generation and no route-helper generation upstream.
- The starter has **no auth screens**; FerrisKit adds them in M4 (section 7, Accounts).

**Auth**

- Present: session login with throttling, remember me, logout, password change and reset, email verification, policies (`#[policy]`), social login.
- API tokens: only a documented `RequestGuard` pattern. Only the application can register guards (`with_auth`).
- **Absent upstream:** two-factor (built here: `.ai/rules/features/two-factor.md`), passkeys (built here: `.ai/rules/features/passkeys.md`).

**Console, testing, agents**

- Console commands: `#[command("name")]` functions, discovered from the app crate (`console.md`).
- Tests: `#[laravel::test]`, `refresh_database()`, `acting_as(&user)`, JSON assertions, factories; tests run in parallel; `cargo nextest` works.
- Agents: the starter commits `AGENTS.md`, `CLAUDE.md`, and eight skills in `.agents/skills/`. Each `laravel-rust` release ships version-matched docs inside the crate.
- **Breaking changes are expected before 1.0.**

## 4. Architecture

### 4.1 Where FerrisKit deviates from Laravel Rust's starter conventions

The starter's `AGENTS.md` asks for "shallow structure over layers of indirection (no speculative repositories or abstract wrappers)" and to keep "a model's factory and policy in the same file as the model". FerrisKit keeps the second and deliberately deviates from the first in one way: **every write is a named Action and every read behind a response is a named Query**. They are not speculative wrappers: they are the single place a use case lives, shared by every delivery channel, and the unit that module privacy and the checks protect (4.3). This is recorded in `AGENTS.md`.

### 4.2 Layout

One crate (the app) organized by feature modules. Whether to split features into workspace crates is decided after the M0 spike (decisions.md).

```text
src/
├── app.rs                     Laravel Rust app configuration
├── console/                   commands (check, ship, review, doctor, flag, make:*)
├── features/
│   └── access_control/        one module per feature
│       ├── mod.rs             the feature's public surface
│       ├── models.rs          models with hooks, factories, policies
│       ├── actions.rs         Create{Model}Action, …; the only write paths
│       ├── queries.rs         {Model}ListQuery, …
│       └── errors.rs          AccessControlError: one variant per broken rule
├── http/
│   ├── handlers/{feature}/    delivery: authorize, call one Action or Query, respond
│   ├── props/{feature}/       typed Inertia props
│   └── api/v1/{feature}/      API handlers and response structs
└── routes/                    web.rs, api.rs
resources/js/pages/{feature}/  pages; types imported from the generated file
tests/
├── architecture.rs            FerrisKit's syn checks (entry point)
├── architecture/              check logic and fixtures
└── {feature}/                 feature tests
.agents/skills/                Laravel Rust's skills plus FerrisKit's
.ai/rules/                     path-scoped rule files, index.md, enforcement.md
docs/                  this spec and the decisions log
```

Features and resources name URLs, route names, and page folders (`/roles`, `pages/roles/`), never the role that uses them (`/admin/...`).

### 4.3 Writes: Actions, and private write paths

- An Action is `{Verb}{Model}Action` with one public `async fn handle(...)`. When it needs the acting user, the first parameter is `actor: &Actor`. It takes typed values, never a request; returns a model, a typed result, or the feature's error; owns the transaction for a multi-step write; and causes side effects only after the write succeeds.
- **Goal: a model's writes are callable only from its feature's Actions.** Module privacy cannot express this with Laravel Rust 0.2's model API (spike (a), decisions.md), so a `syn` check enforces it (`models_are_written_only_through_actions`, M2): no `create!`, `update!`, `.delete()`, `.update()`, `attach`, `detach`, `sync`, `toggle`, or `update_join_row` outside a feature's `actions.rs` (factories, seeders, and tests exempt); no write at all in a `queries.rs`; no bulk write (`update!`/`.delete()` on a query, `insert`, `upsert`, `update_values`) anywhere; no `Actor::trusted` in `src/http/`. Refusing notification, mail, and event dispatch outside Actions is not checked yet.
- Delivery code authorizes first, then calls exactly one Action or Query, then responds.

### 4.4 Reads: Queries

A Query is `{Model}ListQuery`/`{Model}Query` with one public `async fn handle(...)`, taking the actor when the result depends on it, and typed filters, eager-loading what the response needs, returning models or a `Paginator`, and never writing, dispatching, or caching. An index page's main list paginates (25 per page, keeping the query string).

### 4.5 Invariants

| Kind | Mechanism |
| --- | --- |
| A rule about one model's own state | A `Hooks` impl calling `ensure_...()` methods that return the feature's error |
| A rule about a relationship | Join-row writes (`attach`, `detach`, `sync`, `toggle`) run no hooks, so the rule is checked in the feature's Action, inside its transaction with row locks; a `syn` check refuses join-row writes anywhere else. No database triggers (decided 2026-12-09) |
| A bulk write on a guarded model | Refused by a `syn` check, with an allowlist entry and reason per exception |
| A rule spanning several models or systems | In the Action |
| A guard that counts what remains | `lock_for_update()` inside the write's transaction; a concurrency test on Postgres (MySQL deferred, decided 2026-12-09) |

Errors: one enum per feature, one variant per broken rule, each naming its field. The `DomainError` trait (`src/errors.rs`) gives each its field and an `InvalidInput` on it; the renderer that answers a request with it (`422`, or a redirect with errors) lands in M3, because Laravel Rust (0.2, still in 0.3) has no public way to reuse its `InvalidInput` rendering from `errors.render`. Use `#[diagnostic::on_unimplemented]` on FerrisKit's traits so a missing impl explains the fix.

### 4.6 The acting user and typed ids

`Actor` wraps the authenticated user in a private field. A handler gets it from its axum extractor, which requires an authenticated user; console commands, seeders, jobs, and tests use `Actor::trusted(user)`, which the write-path check refuses in `src/http/`. Actions that act for someone take `&Actor`. Typed ids (`RoleId`, …) are not used: models' `Uuid` keys flow through `sync` and `is_in` directly, and a newtype would add conversions at every call without a check that needs it.

### 4.7 Authorization

Policies check permissions, never role names (`policies_decide_by_permission`). Handlers authorize as their first statement, then call one Action or Query (`handlers_authorize_then_call_one_use_case`). Routes carry authentication, verification, and throttling, never permission middleware. Input structs validate and normalize only. The UI gates controls on server-computed abilities in typed props: a page's `can` and navigation's `auth.can`. A domain error reaches the page through one renderer per feature, `domain_error::<T>` in `src/app.rs` (`domain_errors_are_rendered`): a redirect back with the field error, or 422 JSON. Rules: `.ai/rules/handlers.md`, `inputs.md`, `policies.md`, `routes.md`.

### 4.8 Payloads and TypeScript

- Inertia props are typed structs in `src/http/props/` (a module per feature as features arrive); dates leave as ISO 8601 strings.
- TypeScript types are generated with ts-rs (decided in M1) by `laravel types:generate` into `resources/js/types/generated.ts`, and a test fails when it is stale.
- Route helpers are generated by `laravel routes:generate` into `resources/js/routes/{module}.ts`, one export per handler returning Inertia's `{ url, method }`; a test fails when they are stale.
- Props never hold a model or a secret-named field (`props_hold_no_models_or_secrets`); an index page sends `PaginationProps` and its filters; each page's props are pinned by an `insta` snapshot.
- API responses are explicit response structs per endpoint; never `Json(model)`.

### 4.9 FerrisKit's own code (in the app)

FerrisKit's code is ordinary app code: its commands are app commands in `src/console/` with no prefix (`check`, `ship`, …; generators join the framework's `make:` group), its architecture checks are tests in `tests/architecture/` (with `syn` and `walkdir` as dev-dependencies only, so nothing ships in the binary), and its rules and skills are committed files.

**Commands** (port the logic from PHP's `packages/shipkit-core/src/Console/*.php`, not the code):

| Command | Does |
| --- | --- |
| `check` | The one command for every check: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo nextest run` (or `cargo test`; the architecture checks run here), frontend types, lint, and unit tests (`npm test`); generated files are checked by `tests/generated.rs`. Compact output (section 5). **M0**, frontend tests **M1** |
| `types:generate` | Write `resources/js/types/generated.ts` from the props structs. **M1** |
| `routes:generate` | Write `resources/js/routes/{module}.ts` from the app's route table, removing stale generated files. **M1** |
| `ship` | Rebase onto the trunk; run `check`; push only when green; then review. Warn above `batch_lines` changed lines and when the oldest commit is older than `max_age_hours`. Run child processes without the variables the app loaded from `.env`. `--review=now\|ci\|later` picks who reviews; `--pr`, or `WORKFLOW_REQUIRE_APPROVAL`, opens a pull request instead. Worktrees of one clone ship one at a time. **M5** |
| `worktree <name> [--remove]` | A checkout in `.claude/worktrees/` on its own branch from the latest trunk, with its own packages, `.env`, and seeded database. Clears away its own finished ones after a day; never removes one that holds unshipped or uncommitted work |
| `review [<from>..<to>] [--pr=] [--issue=] [--publish]` | Review a range in two fresh read-only agent sessions (standards, spec), falling back to the second runner; file findings as one GitHub issue labelled `review`, or a pull request comment; set a `ferriskit/review` commit status. Refuse a range whose start is not an ancestor of its end. **M5** |
| `review:audit [commit] [--grace=45]` | Fail for a trunk commit with no `ferriskit/review` status. **M5** |
| `check:weakened <range>` | Refuse a range that deletes, thins, or skips a check listed in `.ai/rules/enforcement.md` without a `Weakens-check: <name> <reason>` trailer. **M5** |
| `doctor [--fix] [--force]` | A review runner is installed; the trunk is GitHub's default branch and a ruleset protects it; the `review` label exists; warn about stale `review` issues, an unreviewed trunk, a missing deploy hook, and old flags. Changes GitHub only after asking. **M5** |
| `flag <name> on\|off [--user=]` | Switch a flag for everyone, those not checked yet included, or for one user. **M5** |
| `make:feature {Name}`, `make:action`, `make:query`, `make:mcp-tool` | Scaffold the canonical shape: it compiles, and each new use case or tool comes with a test that fails until it is written. **M5** |

**Architecture checks** (mapping from PHP's `ArchitectureTest.php`, `UseCaseConventionsTest.php`, `enforcement.md`):

| PHP check | In FerrisKit |
| --- | --- |
| Each class in its standard folder | `syn` check (**M5**) |
| Domain never depends on HTTP | `syn` check (**M5**) |
| Writes and side effects only through Actions | `syn` check (4.3) |
| Query objects only read | `syn` check on `queries.rs` |
| One public `handle()` | `syn` check (**M0**); the actor is the `&Actor` type (compiler) |
| No ambient request state in the domain | The same check |
| Index pages paginate | `syn` check: an `index` handler sends `PaginationProps` (**M3**) |
| Every model has a factory | `syn` check (**M5**) |
| Each broken rule its own exception class | Compiler: one enum variant per rule; check every variant has a `field` |
| Props send dates as ISO strings | Check |
| Never list secrets in props or resources | Compiler for hashes and `Encrypted<T>`; `syn` check on secret-named props fields (**M3**) |
| Lists every exposed field, never whole models | `syn` check: no model type in a props field (**M3**) |
| Policies check permissions, never role names | `syn` check (**M3**) |
| No bulk writes on guarded models | Check (4.5) |
| Every Action, Query, and error variant is listed in a feature rule file | `syn` check (**M3**) |
| Controllers authorize first (`RouteAuthorizationTest`) | `syn` check: authorize before the one Action or Query a handler calls (**M3**) |
| Domain exceptions render as validation errors | `syn` check: every `DomainError` is registered with `domain_error::<T>` (**M3**) |
| Feature-named test and handler folders | Check |
| Flags | `syn` check: declared in `src/flags.rs`, named for its function, off until released, named by a test (**M5**) |
| Frontend: shadcn/ui primitives only, file length limits, save button disabled until dirty | Port from PHP |
| A weakened, skipped, or removed check is caught | `check:weakened` (**M5**) |

**Config:** `src/config/workflow.rs` (the trunk, shipping, and the review's runners, models, and efforts) and `src/config/flags.rs`, each field with its environment variable and default. A check's allowlist sits beside the check, each entry with a reason.

## 5. Agent experience requirements

- **One loop command** (`laravel check`) for everything CI runs, and a fast inner loop (`cargo check`, `cargo nextest run <filter>`). Local builds use `sccache` (opt-in via `.cargo/config.local.toml`).
- **Compact, machine-readable output:** one JSON line per tool (`{"tool":"clippy","result":"failed","errors":3,...}`), compiler errors summarized rather than dumped.
- **Errors that teach:** every violation names the rule file and the canonical example.
- **Generators over prose:** `make:feature`, `make:action`, `make:query`, `make:mcp-tool`.
- **Tests that find what an agent misses:** `proptest` for invariants, `insta` for payloads (new dependencies: propose them).
- **Shallow macros:** prefer traits and functions; document `cargo expand`.

## 6. Agent guidance to port

**Skills** (from PHP `packages/shipkit-core/resources/boost/skills/`):

| Port with light edits | Adapt commands and paths | Rewrite |
| --- | --- | --- |
| `grilling` (**M0**), `domain-modeling`, `to-spec`, `to-tickets`, `writing-for-agents`, `retro`, `correct`, `handoff` | `diagnosing-bugs`, `review-diff` | `implement`, `new-feature`, `verify-app`, `upgrade` (FerrisKit's layer only), `pennant-development` (→ feature flags) |

**Ported (M5):** all of them except `upgrade` and `pennant-development`, which the starter's `upgrading-laravel-rust` and `.ai/rules/flags.md` cover. The AI-client parts wait for MCP (section 8). `tests/agent_docs.rs` keeps the guidance true.

Keep Laravel Rust's eight starter skills; FerrisKit's sit on top. They are committed files; there is no install command.

**Rules** (from PHP `packages/shipkit-core/resources/rules/*.md`): `actions` (**M0**), `queries`, `domain`, `migrations`, `factories`, `seeders` (**M2**), `controllers` (handlers), `requests`, `responses`, `policies`, `routes`, `tests`, `js`, `flags`, `branches`, `general`, `enums`, `mcp`. Rewrite each for Rust. **Ported**, with `requests` in `inputs`, `responses` in `props`, `controllers` in `handlers`, `general` in `branches`, and `enums` in the AccessControl rules; `mcp` waits for MCP. Keep `.ai/rules/index.md` and `.ai/rules/enforcement.md`.

**AGENTS.md:** the starter's content plus FerrisKit's section.

## 7. The canonical feature: AccessControl

Port PHP ShipKit's AccessControl (`.ai/rules/features/access-control.md` in the PHP repo) with FerrisKit's own tables and policies instead of Spatie's package.

**Vocabulary.** Role, Permission, protected record (`is_protected`, set only by the bootstrap), system permission (`manage roles resource`, `manage permissions resource`, `assign permissions`, `assign roles`), system role (`super-admin`), assignable permission, super admin, role permission and role assignment (the join rows).

**Invariants:**

| Rule | Error |
| --- | --- |
| The protected marker never changes after creation | `ProtectionMarkerCannotBeChanged` |
| Only the bootstrap creates a protected record; a system record that exists unprotected stops it | `SystemRecordIsNotProtected` |
| A protected role or permission cannot be renamed | `ProtectedRoleCannotBeRenamed`, `ProtectedPermissionCannotBeRenamed` |
| A protected role or permission cannot be deleted | `ProtectedRoleCannotBeDeleted`, `ProtectedPermissionCannotBeDeleted` |
| A role assigned to users cannot be deleted | `RoleIsInUse` |
| A permission granted to roles cannot be deleted (users get permissions only through roles) | `PermissionIsInUse` |
| A protected role always keeps every protected permission | Re-added by `SyncRolePermissionsAction`, as in PHP; the page shows them checked and disabled (no error variant, decided 2026-12-09) |
| The last super admin cannot lose the role or be deleted, under concurrent writes too | `LastSuperAdminCannotBeRemoved` |
| An actor adds or removes only roles whose every permission they hold (`assign permissions` holders exempt) | `RoleExceedsActorPermissions` |

**Actions:** `CreateRoleAction`, `UpdateRoleAction`, `DeleteRoleAction`, `CreatePermissionAction`, `UpdatePermissionAction`, `DeletePermissionAction`, `SyncRolePermissionsAction`, `SyncUserRolesAction`, `BootstrapAccessControlAction`.
**Queries:** `RoleListQuery`, `PermissionListQuery` (paginated, 25, with search), `AssignableRoleListQuery`, `AssignablePermissionListQuery` (with the ids a role grants), `UserRoleListQuery` (with every assignable role).
Built in M2: `src/features/access_control/`, rule file `.ai/rules/features/access-control.md`.
**Pages (built in M3):** `/settings/roles`, `/settings/permissions`, `/settings/users` (assign roles), `/settings/roles/{role}/permissions`, behind a minimal login. Handlers in `src/http/handlers/settings/`, props in `src/http/props/settings/`, pages in `resources/js/pages/Settings/`.
**Tests:** feature tests per page and action, invariant tests, a property test for the last-super-admin rule, and the concurrency test (Postgres; MySQL deferred).

### Accounts (built in M4)

A user's own account, on what Laravel Rust provides: open registration (`RegisterUserAction`), password reset (`Passwords<User>`), required email verification (`EmailVerification<User>`, `RequireVerifiedEmail` on the dashboard and every settings page but the profile), and two settings pages, Profile (`UpdateProfileAction`, `DeleteAccountAction`, `UserPolicy`) and Password (`Auth::update_password`). Sensitive forms ask for the current password. Code in `src/features/accounts/`, rule file `.ai/rules/features/accounts.md`, tests in `tests/accounts/`. `registrations::store` is the handler check's one guest entry.

### Two-factor (built 2026-12-22)

Codes from an authenticator app after the password, on the site and the API, with recovery codes, a setup page (`/settings/two-factor`), and a password confirmation before it. Code in `src/features/two_factor/`, rule file `.ai/rules/features/two-factor.md`, tests in `tests/two_factor/`.

### Passkeys (built 2026-12-22)

Signing in with a device, in place of the password and the code, and confirming who is there with one. A settings page (`/settings/passkeys`) adds and removes them. The site only; the API signs in with a password or a token. Code in `src/features/passkeys/`, rule file `.ai/rules/features/passkeys.md`, tests in `tests/passkeys/`.

## 8. Out of scope now, and what to watch upstream

| Piece | Upstream status on 2026-12-22 |
| --- | --- |
| Passkeys | #409 closed unmerged. **Built here instead** (`.ai/rules/features/passkeys.md`) |
| MCP server | Open PR #1142. **Built here instead**: tools, a resource for each role, and the `review_access` prompt (`.ai/rules/mcp.md`) |
| Two-factor authentication | #269 closed unmerged. **Built here instead** (`.ai/rules/features/two-factor.md`) |
| Personal access tokens | #268 closed unmerged. **Built here instead**, on 0.4.0's `RequestGuard` (`.ai/rules/api.md`) |
| OAuth2 server | Nothing upstream. **Built here instead**, for the MCP tools only (`.ai/rules/features/connected-apps.md`) |
| Social login | Present upstream; not a FerrisKit feature yet |

Also out of scope: publishing crates, a public release, and migrating any real application.

## 9. Milestones

Each milestone ends with everything green under `check` and a short report: verified, assumed, unresolved.

- **M0: foundations and spikes.** Spikes (a) privacy, (b) single vs feature crates, (c) hooks in transactions; `check` with compact output; one `syn` check shown failing on a fixture first; `AGENTS.md` section, `.ai/rules/index.md`, `enforcement.md`, one rule, one ported skill; nextest and sccache set up.
- **M1: payloads and frontend plumbing.** TypeScript generator (propose), route helpers (decide), shadcn/ui and frontend checks.
- **M2: AccessControl domain** (done; report in decisions.md). Models with hooks, relationship-invariant mechanism, bulk-write check, error enum and renderer, `Actor`, Actions and Queries, bootstrap, factories and seeders; every invariant test shown failing first; property and concurrency tests.
- **M3: AccessControl delivery** (done; report in decisions.md). Minimal login and logout (decided 2026-12-09), handlers, policies, typed props and abilities, routes, pages, feature tests; `verify-app`.
- **M4: auth screens** (done; report in decisions.md) on what Laravel Rust provides: registration (open), password reset, required email verification, and Profile and Password settings, with the current password on sensitive forms (decided 2026-12-09).
- **M5: workflow.** `ship`, `review`, `check:weakened`, `doctor`, generators; remaining skills and rules; CI.

**Checkpoint at Laravel Rust 1.0:** reassess section 8, and replace the OAuth server, two-factor, and passkeys if the framework ships its own.

## 10. Decisions the user owns

Ask, do not assume (made decisions are in decisions.md):
1. New dependencies.
2. ~~Single crate vs feature crates~~: one crate (decided 2026-12-09).
3. ~~The relationship-invariant mechanism~~: in the Actions, guarded by a `syn` check (decided 2026-12-09).
4. ~~Route helpers~~: generate them (decided 2026-12-09).
5. When a FerrisKit convention should differ from PHP ShipKit's.

## 11. Working rules for this repository

- Trunk-based: small increments, each with its test, built in a worktree and pushed to `main` with `laravel ship` as soon as every check is green. Ask first when a revert could not undo the change.
- For a behaviour change or a bug fix, show a regression test failing without the change first.
- Never weaken, skip, or work around a check; a change to a check says why in its commit message.
- Read the installed Laravel Rust docs for every API you use.
- Keep this document and decisions.md current in the same change.
