---
paths:
    - 'tests/**'
---

# Tests

## Group by feature, one file per page

A feature's tests live in `tests/{feature}/` as one binary (`main.rs` lists the modules), with shared setup in `support.rs`. A page gets one file named for it (`role_pages.rs`, `user_pages.rs`); policy, Action, and Query tests get theirs (`policies.rs`, `actions.rs`, `queries.rs`).

## Cover the boundary in order

For each handler: guest (redirect to login), forbidden (403 for a user without the permission), validation, success (response and database state), then invariants (the domain error on its field). One behaviour per test.

## Snapshot every page's props

Each page has one `insta::assert_json_snapshot!(page.page().props, { ".…id" => "[id]" })` test that redacts ids. A diff in a snapshot is a change in what the browser receives: read it before accepting it. Pending `.snap.new` files are git-ignored.

## Leave `.env`'s database alone

An app built with `app::testing::configure()` runs in a rolled-back copy of the database. `environment()` is for the rare test that needs real commits, and has no database until the test passes its own name to `app::testing::on_database`.

## Assert on processes by pattern

`process::fake()`'s `assert_ran` and `assert_not_ran` compare whole command lines, so a `*` in them matches nothing and `assert_not_ran` always passes. Use the `MatchingAssertions` in `tests/workflow/support.rs` for patterns.

## Show it failing first

Before a behaviour change, show its test failing (remove the route or the rule, run, restore). An architecture check is proven on fixtures in `tests/architecture/fixtures/` and broken once on purpose in the real source.

## Test in a browser what only a browser does

`npm run test:browser` builds the assets and drives an installed Chrome (`CHROME_PATH` to name another) through `tests/browser/`, with the app on port 8002 and the database `ferriskit_browser`, which it empties; a worktree gets a port and a database of its own. A new page must be listed in `pages.test.mjs`. Keep focus, dialogs, drag and drop, and layout here; test everything else in Rust. `laravel check` leaves it out, because it takes a minute and needs Chrome; CI runs it.

`accessibility.mjs` also fails a page for a control, image, or heading without a name; text below WCAG AA's contrast; not exactly one `h1` and one `main`; a skipped heading level; a repeated id; a label or description that points nowhere; and a control hidden from screen readers. `accessibility.test.mjs` plants each fault and expects it reported. A pass is not proof: reading order, unclear names, confusing focus, and contrast over images or on hover need a person.

## Run the narrowest test, then everything

`cargo nextest run --test access_control role_pages` while iterating; `laravel check` before every commit.
