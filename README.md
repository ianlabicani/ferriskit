# FerrisKit

A starter kit for [Laravel for Rust](https://laravel.com/rust/docs), shaped so coding agents can work in it unsupervised and be trusted. It is the Rust counterpart of ShipKit, for Laravel PHP. Everything here is your app's own code: there is no package to update.

## What is in it

- **Accounts:** sign up, log in, email verification, password reset, profile, API tokens.
- **Access control:** roles and permissions that guard their own rules, with pages to manage them.
- **A JSON API** at `/api/v1`, signed in with bearer tokens.
- **A frontend** on Inertia, React, TypeScript, Tailwind, and shadcn/ui, with types and route helpers generated from the Rust code.
- **Checks that teach:** every rule an agent could break has a check that fails and names the fix. `.ai/rules/enforcement.md` lists them.
- **A way to ship:** small commits on `main`, feature flags, and a review of every push by a fresh agent session.

## Start a project

You need Rust, Node 22 or later, and Postgres.

```shell
cp .env.example .env
npm install
cargo run -- init --name "Acme Shop"
cargo run -- key:generate
createdb acme_shop
cargo run -- migrate:fresh --seed
npm run dev
```

`init` prints nothing you can't read in `git diff`. The seeder creates `admin@example.com` with the password `password`, for local use only; everywhere else, staging included, needs `SUPER_ADMIN_EMAIL` and `SUPER_ADMIN_PASSWORD`.

## Work on it

| Command | What it does |
| --- | --- |
| `cargo run -- check` | Every check CI runs, one JSON line per tool |
| `cargo run -- make:feature Billing` | A new feature; `make:action`, `make:query`, and `make:mcp-tool` add to it |
| `cargo run -- ship` | Rebase, check, push, and review |
| `cargo run -- worktree orders-export` | A checkout with its own branch and database, for each change |
| `cargo run -- doctor` | Check the GitHub settings and tools the workflow relies on |
| `cargo run -- flag` | Switch a feature flag on or off |

With the `laravel` CLI installed, `laravel check` is the same as `cargo run -- check`.

Agents start from `AGENTS.md`. The spec is `docs/spec.md`, and the reasons behind it are in `docs/decisions.md`.

## License

[MIT](https://opensource.org/licenses/MIT), as is Laravel for Rust, which this kit is built from.
