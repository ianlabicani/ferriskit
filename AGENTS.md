# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
- `grilling` — Stress-test a plan, decision, or idea a round of questions at a time (FerrisKit).
- `review-diff` — Review a range of commits on two axes, the rules and the spec (FerrisKit).
- `verify-app` — Start the app, sign in as the seeded admin in the browser pane, and walk the pages a change touches (FerrisKit).

# FerrisKit

This app is FerrisKit: a starter kit, shaped so coding agents can work in it unsupervised and be trusted. The codebase is the agent's memory, so every pattern has one canonical example, and every rule an agent could break is enforced by a check that fails. The spec is `docs/spec.md`; decisions and spike results are in `docs/decisions.md`. As with Laravel's PHP starter kits, everything here is your app's own code.

## The loop

- Full check, the same as CI: `laravel check` (or `cargo run -- check`). It prints one JSON line per tool and exits non-zero when any fails. Run it before every commit you push.
- Inner loop: `cargo check`, then `cargo nextest run <filter>`.
- Architecture checks parse the code with `syn` and live in `tests/architecture/`; each violation names the rule file and the fix.
- New code starts from `laravel make:feature`, `make:action`, and `make:query`.
- After changing a props struct, run `laravel types:generate`; after changing a route, run `laravel routes:generate`. Commit what they write; `tests/generated.rs` fails when either is stale.

## Where FerrisKit deviates from the starter conventions above

The starter asks for "no speculative repositories or abstract wrappers". FerrisKit keeps that, with one deliberate exception: **every write is a named Action and every read behind a response is a named Query**, in `src/features/{feature}/actions.rs` and `queries.rs`, each with one `pub async fn handle`. They are not wrappers: each is the single place a use case lives, shared by every caller (web, API, jobs, commands), and the unit the checks protect. Do not inline them into handlers to "simplify".

## Rules

Before planning or editing a file, read the rule files `.ai/rules/index.md` maps its path to. `.ai/rules/enforcement.md` pairs each rule with its check. Never weaken, skip, or delete a check to get a change through.

## Workflow

- Trunk-based: small commits on `main`, each with its test. Push only when the user asks, with `laravel ship`: it rebases, runs every check, pushes, and reviews (`.ai/rules/branches.md`).
- Work that is not ready for users goes behind a flag (`.ai/rules/flags.md`).
- `laravel doctor` checks the GitHub settings and tools this relies on.
- For a behaviour change or bug fix, show a test failing without the change first.
- Read the installed Laravel Rust docs for every API you use (`writing-laravel-rust-apps`); cite the doc when a decision depends on it.
- Keep `docs/spec.md` and `docs/decisions.md` current in the same change.

## Skills by situation

- Stress-testing a plan or decision: `grilling`.
- Reviewing commits: `review-diff`.
- After changing a page, a handler, or shared props: `verify-app`.
- Everything else: the Laravel Rust skills listed above. More FerrisKit skills are ported in later milestones.

## Sub-agents

Pass `model` and `effort` explicitly. haiku for searches and mechanical edits; sonnet for implementation; opus for review, planning, and tricky debugging. Never `max`.
