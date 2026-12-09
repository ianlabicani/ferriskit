# ShipKit Rust: specification

> Facts about Laravel Rust were verified on 2026-12-08 against `laravel-rust` 0.2 (framework commit `eb0a7ab`) and the `laravel/rust` starter, and rechecked on 2026-12-09 against the installed 0.2.0 crate. Where something was not verified, this document says so. Never assume a Laravel Rust API from Laravel PHP: read the installed framework docs (`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints where they are). Decisions made since the first draft are logged in [decisions.md](decisions.md); this document is kept in step with them.

## 1. What ShipKit is, and why a Rust version

ShipKit is a Laravel starter kit (PHP, Inertia React) shaped so coding agents can work in it unsupervised and be trusted. Its idea: **the codebase is the agent's memory, so every pattern has one canonical example, and every rule an agent could break is enforced by a check that fails, not by prose.** On top of standard Laravel it adds:

- **Writes go through Actions, reads through Queries.** One named use case per type, one public `handle()`, shared by web, API, MCP tools, and jobs.
- **Invariants hold for every caller.** Business rules live on the model and run on every create, save, and delete, even with model events silenced; bulk writes that would skip them are refused.
- **Authorization is separate from invariants.** A policy decides whether this actor may try; an invariant decides whether the operation is valid at all. Each broken rule is a named error.
- **The acting user is explicit** (`actor`), never read from ambient request state.
- **Typed payloads.** Inertia props are typed structs; the TypeScript types are generated from them, never hand-written; every exposed field is listed, and secrets never leave.
- **An agent workflow:** skills (`to-spec`, `to-tickets`, `implement`, `review-diff`, …), path-scoped rule files, trunk-based development with `shipkit:ship` (rebase, run every check, push only when green, then review), a non-blocking review that files findings as `review` issues, and a gate that refuses a weakened check.

The PHP kit is at <https://github.com/shipwithian/shipkit>, with a local checkout at `/Users/ianlabicani/Desktop/DEV/REPOS/OPEN-SOURCE/shipkit` (read-only reference from this project). It stays the product until Laravel Rust reaches 1.0.

**Why Rust.** The compiler is a reviewer that never tires, and many of ShipKit's PHP checks (which scan source text with regexes, and have holes) can become things the compiler refuses outright. The goal is a structure in which the mistakes cannot be written, plus a fast, quiet loop around the compiler.

**The plan.** Build ShipKit Rust alongside Laravel Rust's betas, so that when Laravel Rust 1.0 ships, the conventions, the trust layer, and a canonical feature are ready. Until then ShipKit Rust is **0.x and not for production apps**; it owes no backward compatibility.

**Shape: a starter kit, not a package** (decided 2026-12-09, see decisions.md). Like Laravel's own starter kits, ShipKit Rust is an application you start from and own. Everything ShipKit adds (commands, checks, rules, skills) lives in this repository's app crate and files; there is no `shipkit-core` crate. Upgrading ShipKit in an app built from it means applying its changelog by hand.

## 2. Principles for every decision

1. **Prefer a compile error to a check, and a check to a rule.** Types and module privacy first; a `syn`-based check for what types cannot express; prose only for judgement.
2. **One canonical example per pattern.** Agents copy what they see. AccessControl is the example every rule points to.
3. **Every error says how to fix it**, naming the rule file and the canonical example.
4. **Fast, compact feedback.** One command for the full check; compact machine-readable output.
5. **Build on Laravel Rust, never around it.** Use its hooks, policies, validation, factories, and testing. Where ShipKit deviates from Laravel Rust's conventions (4.1), say so and why, in the rule file.
6. **Do not build what upstream is about to ship** (section 8).
7. **Add no dependency without the user's approval.**

## 3. Laravel Rust today: verified facts that shape the design

Sources: framework source <https://github.com/laravel/rust-framework> and its `docs/`; the installed crates under `~/.cargo/registry/src/*/laravel-rust-*-0.2.0`.

**Model writes and invariants**

- `#[model(hooks)]` plus `impl Hooks` gives `creating(&mut Draft<Self>)`, `updating(&mut self, &Changes<Self>)`, and `deleting(&self)`. A hook may change pending values or return an error to abort the write.
- `quietly()`, `delete_quietly()`, and `model::without_events` mute **events only; hooks still run**.
- **Bulk writes skip hooks and events:** `update!`/`update`/`delete` on a query, `insert`, `upsert`, `update_values`. There is no switch to refuse them.
- **Join-row (many-to-many) writes have no hooks:** `attach`, `detach`, `sync`, `toggle`, `update_join_row`.
- Model events (`Created<M>`, `Updated<M>`, `Deleted<M>`) are dispatched after single-model writes and, inside a transaction, wait for commit and are skipped on rollback.
- Pessimistic locking: `lock_for_update()`, `skip_locked()`; `transaction_with_attempts` retries deadlocks. SQLite has no row locks.
- **Hooks and transactions** (source, 0.2.0): the hook runs immediately before the write on the same connection (`model/create.rs` `CreateBuilder::run`, `model/update.rs` `write_changes`, `model/write.rs` `delete`). A single-model write opens no transaction of its own (only a create that writes related rows does), so a hook joins the caller's transaction. Pinned by `tests/shipkit/hooks.rs`.

**HTTP, API, frontend**

- `src/routes/web.rs` (session, CSRF) and `src/routes/api.rs` (stateless, `/api` prefix).
- Input is a typed struct with validation rules; API routes get `422` with `message` and `errors`.
- Responses: `Json<T: Serialize>`. **No API Resources**: the response struct is the contract. Password hashes and `Encrypted<T>` do not implement `Serialize`.
- Inertia with React, TypeScript, Tailwind, Vite Plus. **The starter types page props by hand.** No TypeScript type generation and no route-helper generation upstream.
- The starter has **no auth screens**.

**Auth**

- Present: session login with throttling, remember me, logout, password change and reset, email verification, policies (`#[policy]`), social login.
- API tokens: only a documented `RequestGuard` pattern. Only the application can register guards (`with_auth`).
- **Absent:** two-factor, passkeys, personal access tokens, OAuth2 server, MCP server (section 8).

**Console, testing, agents**

- Console commands: `#[command("name")]` functions, discovered from the app crate (`console.md`).
- Tests: `#[laravel::test]`, `refresh_database()`, `acting_as(&user)`, JSON assertions, factories; tests run in parallel; `cargo nextest` works.
- Agents: the starter commits `AGENTS.md`, `CLAUDE.md`, and eight skills in `.agents/skills/`. Each `laravel-rust` release ships version-matched docs inside the crate.
- **Breaking changes are expected before 1.0.**

## 4. Architecture

### 4.1 Where ShipKit deviates from Laravel Rust's starter conventions

The starter's `AGENTS.md` asks for "shallow structure over layers of indirection (no speculative repositories or abstract wrappers)" and to keep "a model's factory and policy in the same file as the model". ShipKit keeps the second and deliberately deviates from the first in one way: **every write is a named Action and every read behind a response is a named Query**. They are not speculative wrappers: they are the single place a use case lives, shared by every delivery channel, and the unit that module privacy and the checks protect (4.3). This is recorded in `AGENTS.md`.

### 4.2 Layout

One crate (the app) organized by feature modules. Whether to split features into workspace crates is decided after the M0 spike (decisions.md).

```text
src/
├── app.rs                     Laravel Rust app configuration
├── console/shipkit/           ShipKit's commands (shipkit:check, later ship/review/doctor/make:*)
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
├── architecture.rs            ShipKit's syn checks (entry point)
├── architecture/              check logic and fixtures
└── {feature}/                 feature tests
.agents/skills/                Laravel Rust's skills plus ShipKit's
.ai/rules/                     path-scoped rule files, index.md, enforcement.md
docs/shipkit/                  this spec and the decisions log
```

Features and resources name URLs, route names, and page folders (`/roles`, `pages/roles/`), never the role that uses them (`/admin/...`).

### 4.3 Writes: Actions, and private write paths

- An Action is `{Verb}{Model}Action` with one public `async fn handle(...)`. When it needs the acting user, the first parameter is `actor: &Actor`. It takes typed values, never a request; returns a model, a typed result, or the feature's error; owns the transaction for a multi-step write; and causes side effects only after the write succeeds.
- **Goal: a model's writes are callable only from its feature's Actions.** Module privacy cannot express this with Laravel Rust 0.2's model API (spike (a), decisions.md), so a `syn` check enforces it: no `create!`, `update!`, `.delete()`, `.update()`, `insert`, `upsert`, `update_values`, `attach`, `detach`, `sync`, `toggle`, `update_join_row`, or notification/mail/event dispatch on a model outside its feature's `actions.rs` (and its tests, factories, and seeders).
- Delivery code authorizes first, then calls exactly one Action or Query, then responds.

### 4.4 Reads: Queries

A Query is `{Model}ListQuery`/`{Model}Query` with one public `async fn handle(...)`, taking the actor and typed filters, eager-loading what the response needs, returning models or a `Paginator`, and never writing, dispatching, or caching. An index page's main list paginates (25 per page, keeping the query string).

### 4.5 Invariants

| Kind | Mechanism |
| --- | --- |
| A rule about one model's own state | A `Hooks` impl calling `ensure_...()` methods that return the feature's error |
| A rule about a relationship | Relationship writes only in the feature's Actions, with the rule checked in the Action; optional database trigger. Decide in M2 |
| A bulk write on a guarded model | Refused by a `syn` check, with an allowlist entry and reason per exception |
| A rule spanning several models or systems | In the Action |
| A guard that counts what remains | `lock_for_update()` inside the write's transaction; a concurrency test on MySQL and Postgres |

Errors: one enum per feature, one variant per broken rule, each naming its field. ShipKit's error renderer turns a domain error into a validation error on that field (`422`). Use `#[diagnostic::on_unimplemented]` on ShipKit's traits so a missing impl explains the fix.

### 4.6 The acting user and typed ids

`Actor` wraps the authenticated user and can be constructed only by ShipKit's extractor. Actions and Queries take `&Actor`. Consider typed ids (`RoleId`, …) where model keys allow it (verify in M2).

### 4.7 Authorization

Policies check permissions, never role names. Handlers authorize as their first statement. Routes carry authentication, verification, and throttling, never permission middleware. Input structs validate and normalize only. The UI gates controls on server-computed abilities in typed props.

### 4.8 Payloads and TypeScript

- Inertia props are typed structs in `src/http/props/{feature}/`; dates leave as ISO 8601 strings.
- TypeScript types are generated from those structs into one file, and the check fails when it is stale. `ts-rs` vs `specta`: compare in M1 and propose one.
- Named-route helpers: decide in M1.
- API responses are explicit response structs per endpoint; never `Json(model)`.

### 4.9 ShipKit's own code (in the app)

There is no `shipkit-core` crate. ShipKit's commands live in `src/console/shipkit/`, its architecture checks in `tests/architecture*` (with `syn` and `walkdir` as dev-dependencies only, so nothing ships in the binary), and its rules and skills as committed files.

**Commands** (port the logic from PHP's `packages/shipkit-core/src/Console/*.php`, not the code):

| Command | Does |
| --- | --- |
| `shipkit:check` | The one command for every check: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo nextest run` (or `cargo test`; the architecture checks run here), frontend types and lint, later generated types up to date. Compact output (section 5). **M0** |
| `shipkit:ship` | Rebase onto the trunk; run `shipkit:check`; push only when green; then review. Warn above `batch_lines` changed lines and when the oldest commit is older than `max_age_hours`. Run child processes without the variables the app loaded from `.env` |
| `shipkit:review <from>..<to> [--publish]` | Review a range in a fresh read-only agent session (standards, spec); file findings as one GitHub issue labelled `review`; set a `shipkit/review` commit status. Refuse a range whose start is not an ancestor of its end |
| `shipkit:checks <range>` | Refuse a range that deletes, thins, or skips a check listed in `.ai/rules/enforcement.md` without a `Weakens-check: <Name> <reason>` trailer |
| `shipkit:doctor [--fix]` | Trunk is GitHub's default branch, `review` label exists, no leftover branches; warn about stale `review` issues |
| `make:feature {Name}`, `make:action`, `make:query` | Scaffold the canonical shape, compiling and tested |

**Architecture checks** (mapping from PHP's `ArchitectureTest.php`, `UseCaseConventionsTest.php`, `enforcement.md`):

| PHP check | In ShipKit Rust |
| --- | --- |
| Each class in its standard folder | Module layout check |
| Domain never depends on HTTP | Module dependency check |
| Writes and side effects only through Actions | `syn` check (4.3) |
| Query objects only read | `syn` check on `queries.rs` |
| One public `handle()` | `syn` check (**M0**); the actor is the `&Actor` type (compiler) |
| No ambient request state in the domain | Check that domain modules never take a `Request` |
| Index pages paginate | `syn` check |
| Every model has a factory | Check, with an allowlist |
| Each broken rule its own exception class | Compiler: one enum variant per rule; check every variant has a `field` |
| Props send dates as ISO strings | Check |
| Never list secrets in props or resources | Compiler for hashes and `Encrypted<T>`; check other secret-named fields |
| Lists every exposed field, never whole models | Check |
| Policies check permissions, never role names | Check |
| No bulk writes on guarded models | Check (4.5) |
| Every Action, Query, and error variant is listed in a feature rule file | Check |
| Feature-named test and handler folders | Check |
| Flags | Port onto Laravel Rust feature flags |
| Frontend: shadcn/ui primitives only, file length limits, save button disabled until dirty | Port from PHP |
| A weakened, skipped, or removed check is caught | `shipkit:checks` |

**Config:** `workflow.trunk` (default `main`), `review.{model,effort,timeout}` (`sonnet`, `low`, 1800 s), `ship.{batch_lines: 400, max_age_hours: 24, review_issue_days: 2}`, `architecture.*` allowlists, each entry with a reason. Lives in `src/config/` when the first command needs it.

## 5. Agent experience requirements

- **One loop command** (`laravel shipkit:check`) for everything CI runs, and a fast inner loop (`cargo check`, `cargo nextest run <filter>`). Local builds use `sccache` (opt-in via `.cargo/config.local.toml`) and the starter's shared build-dir.
- **Compact, machine-readable output:** one JSON line per tool (`{"tool":"clippy","result":"failed","errors":3,...}`), compiler errors summarized rather than dumped.
- **Errors that teach:** every violation names the rule file and the canonical example.
- **Generators over prose:** `make:feature`, `make:action`, `make:query`.
- **Tests that find what an agent misses:** `proptest` for invariants, `insta` for payloads (new dependencies: propose them).
- **Shallow macros:** prefer traits and functions; document `cargo expand`.

## 6. Agent guidance to port

**Skills** (from PHP `packages/shipkit-core/resources/boost/skills/`):

| Port with light edits | Adapt commands and paths | Rewrite |
| --- | --- | --- |
| `grilling` (**M0**), `domain-modeling`, `to-spec`, `to-tickets`, `writing-for-agents`, `retro`, `correct`, `handoff` | `diagnosing-bugs`, `review-diff` | `implement`, `new-feature`, `verify-app`, `upgrade` (ShipKit's layer only), `pennant-development` (→ feature flags) |

Keep Laravel Rust's eight starter skills; ShipKit's sit on top. They are committed files; there is no install command.

**Rules** (from PHP `packages/shipkit-core/resources/rules/*.md`): `actions` (**M0**), `queries`, `domain`, `controllers` (handlers), `requests`, `responses`, `policies`, `routes`, `migrations`, `factories`, `seeders`, `tests`, `js`, `flags`, `branches`, `general`, `enums`, `mcp`. Rewrite each for Rust. Keep `.ai/rules/index.md` and `.ai/rules/enforcement.md`.

**AGENTS.md:** the starter's content plus ShipKit's section.

## 7. The canonical feature: AccessControl

Port PHP ShipKit's AccessControl (`.ai/rules/features/access-control.md` in the PHP repo) with ShipKit's own tables and policies instead of Spatie's package.

**Vocabulary.** Role, Permission, protected record (`is_protected`, set only by the bootstrap), system permission (`manage roles resource`, `manage permissions resource`, `assign permissions`, `assign roles`), system role (`super-admin`), assignable permission, super admin, role permission and role assignment (the join rows).

**Invariants:**

| Rule | Error |
| --- | --- |
| The protected marker never changes after creation | `ProtectionMarkerCannotBeChanged` |
| Only the bootstrap creates a protected record; a system record that exists unprotected stops it | `SystemRecordIsNotProtected` |
| A protected role or permission cannot be renamed | `ProtectedRoleCannotBeRenamed`, `ProtectedPermissionCannotBeRenamed` |
| A protected role or permission cannot be deleted | `ProtectedRoleCannotBeDeleted`, `ProtectedPermissionCannotBeDeleted` |
| A role assigned to users cannot be deleted | `RoleIsInUse` |
| A permission assigned to roles or users cannot be deleted | `PermissionIsInUse` |
| A protected role always keeps every protected permission | `ProtectedPermissionCannotBeRemoved` |
| The last super admin cannot lose the role or be deleted, under concurrent writes too | `LastSuperAdminCannotBeRemoved` |
| An actor adds or removes only roles whose every permission they hold (`assign permissions` holders exempt) | `RoleExceedsActorPermissions` |

**Actions:** `CreateRoleAction`, `UpdateRoleAction`, `DeleteRoleAction`, `CreatePermissionAction`, `UpdatePermissionAction`, `DeletePermissionAction`, `SyncRolePermissionsAction`, `SyncUserRolesAction`, `BootstrapAccessControlAction`.
**Queries:** `RoleListQuery`, `PermissionListQuery` (paginated, 25, with search), `AssignableRoleListQuery`, `AssignablePermissionListQuery`, `UserRoleListQuery`.
**Pages:** `/roles`, `/permissions`, `/users` (assign roles), role permissions editing.
**Tests:** feature tests per page and action, invariant tests, a property test for the last-super-admin rule, and the concurrency test (MySQL and Postgres).

## 8. Out of scope now, and what to watch upstream

| Piece | Upstream status on 2026-12-08 |
| --- | --- |
| Passkeys | Open PR laravel/rust-framework#409 |
| MCP server | Open PRs #321 and #595 (`rmcp`), conformance suite #322 |
| Two-factor authentication | #269 closed unmerged |
| Personal access tokens | #268 closed unmerged |
| OAuth2 server | Nothing upstream. Decide at Laravel Rust 1.0 |
| Social login | Present upstream; not a ShipKit feature yet |

Also out of scope: publishing crates, a public release, and migrating any real application.

## 9. Milestones

Each milestone ends with everything green under `shipkit:check` and a short report: verified, assumed, unresolved.

- **M0: foundations and spikes.** Spikes (a) privacy, (b) single vs feature crates, (c) hooks in transactions; `shipkit:check` with compact output; one `syn` check shown failing on a fixture first; `AGENTS.md` section, `.ai/rules/index.md`, `enforcement.md`, one rule, one ported skill; nextest and sccache set up.
- **M1: payloads and frontend plumbing.** TypeScript generator (propose), route helpers (decide), shadcn/ui and frontend checks.
- **M2: AccessControl domain.** Models with hooks, relationship-invariant mechanism, bulk-write check, error enum and renderer, `Actor`, Actions and Queries, bootstrap, factories and seeders; every invariant test shown failing first; property and concurrency tests.
- **M3: AccessControl delivery.** Handlers, policies, typed props and abilities, routes, pages, feature tests; `verify-app`.
- **M4: auth screens** on what Laravel Rust provides.
- **M5: workflow.** `shipkit:ship`, `shipkit:review`, `shipkit:checks`, `shipkit:doctor`, generators; remaining skills and rules; CI.

**Checkpoint at Laravel Rust 1.0:** reassess section 8, decide the OAuth server, then plan API tokens, two-factor, passkeys, MCP, and the API.

## 10. Decisions the user owns

Ask, do not assume (made decisions are in decisions.md):
1. New dependencies.
2. Single crate vs feature crates, after the M0 spike.
3. The relationship-invariant mechanism, after M2's investigation.
4. Route helpers: generate or skip.
5. When a ShipKit Rust convention should differ from PHP ShipKit's.

## 11. Working rules for this repository

- Trunk-based: work on `main` in small increments, each with its test; until `shipkit:ship` exists, run `laravel shipkit:check` before every push, and push only when the user asks.
- For a behaviour change or a bug fix, show a regression test failing without the change first.
- Never weaken, skip, or work around a check; a change to a check says why in its commit message.
- Read the installed Laravel Rust docs for every API you use.
- Keep this document and decisions.md current in the same change.
