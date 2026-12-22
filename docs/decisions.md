# FerrisKit: decisions and spike results

Newest last. Each entry: what was decided or found, why, and the evidence. Checked against `laravel-rust` 0.2.0.

## 2026-12-09: A starter kit, not a package

**Decision (user).** No `shipkit-core` crate (as the first draft of the spec proposed). The kit's commands, checks, rules, and skills live in this app, the way Laravel's starter kits do: you start from the kit and own all of it.
**Why.** Matches how Laravel starter kits work; no package API to design or version while Laravel Rust is pre-1.0.
**Cost.** No version-matched updates (the drafted `shipkit:skills` install command is dropped). An app built from FerrisKit picks up kit changes by applying the changelog by hand.

## 2026-12-09: Dependencies approved for M0

**Decision (user).** `syn` (features `full`, `visit`) and `walkdir` as **dev-dependencies only**, for the architecture checks in `tests/architecture*`; nothing ships in the binary. Local tools: `cargo-nextest` and `sccache` (Homebrew).
**Why syn.** PHP ShipKit's checks scan source text with regexes and miss code that comments, macros, or formatting disguise. Parsing closes those holes.

## 2026-12-09: Build speed

- `sccache` is opt-in per machine: `build.rustc-wrapper = "sccache"` in `.cargo/config.local.toml`, which `.cargo/config.toml` includes optionally and git ignores. Contributors without sccache still build.
- `cargo-nextest` with a quiet profile (`.config/nextest.toml`: print failures only). `check` falls back to `cargo test` when nextest is missing.
- **Linker: no change.** macOS's default linker (ld-prime, Xcode 15+) is already fast; mold does not target macOS. Revisit if link time shows up in timings.
- CI keeps `Swatinem/rust-cache` rather than sccache, and installs nextest with `taiki-e/install-action`.

## 2026-12-09: Spike (a): can module privacy keep a model's writes inside its feature?

**Answer: no.** A model with **private fields** in `features::spike::models`, re-exported from `features::spike`, could still be written from `src/http/` with `create!(Note { .. })`, `update!(note { .. })`, a bulk `update!(Note::query() { .. })`, `Note::query().filter(..).delete()`, and `note.delete()`. All compiled (a deliberate type error in the same file proved the file was compiled). The column constants (`Note::name`) are reachable from outside too. The only privacy lever is hiding the model type itself from delivery code, which would block route model binding and passing models to props, so it is rejected.
**Consequence.** "Writes only in the feature's `actions.rs`" is enforced by a `syn` check (M2), as spec 4.3 says.

## 2026-12-09: Spike (b): one crate or feature crates?

**Tried.** A workspace crate `crates/spike_notes` (depending on `laravel-rust` with `default-features = false, features = ["database-postgres"]`) with a `#[model(hooks)]` model, an Action, and a `#[command]`; the app depended on it and called the Action from a route.
**Found.**
- Models, hooks, `create!`, and Actions work from a feature crate; the route test passed.
- `#[command]` functions in a feature crate are **not** discovered (`unknown command`): auto-discovery covers only the `app` crate (`console.md`, "Registering commands"). Each feature crate would need its own service provider calling `app.discover(..)`, and so would migrations.
- Incremental `cargo build --tests` after a function-body edit: 1.9 s in the feature crate vs 1.6 s in the app crate. Editing a feature crate rebuilds the app crate that depends on it, so at this size there is no win.
**Recommendation.** Stay one crate. Enforce feature dependency direction with a `syn` check instead. Revisit if the app grows enough for build times to matter. **Decided (user, 2026-12-09): one crate.**

## 2026-12-09: Spike (c): does a hook run in the write's transaction?

**Answer: yes, it joins the caller's transaction.** Source: `creating`/`updating`/`deleting` run immediately before the write on the same connection (`model/create.rs` `CreateBuilder::run`, `model/update.rs` `write_changes`, `model/write.rs` `delete`), and `database.md` (Transactions) says every query on the transaction's connection joins it. A single-model write opens no transaction itself, so an Action that needs a hook's reads and writes to be atomic with its own must open one (`db::transaction`).
**Pinned by** `tests/model_hooks.rs`: a hook that creates a marker row commits with its model, and rolls back with the caller's transaction. The rollback test was shown failing when the transaction commits instead.

## 2026-12-09: M0 report

**Verified.**
- `laravel check` runs fmt, clippy, nextest (falling back to `cargo test`), `npm run types:check`, and `npm run check`, printing one JSON line per tool; all pass locally (about 5 s warm). With a deliberate misformat, unused variable, and a second public method on an Action, it reported all three with file and line or the violation and fix, and exited 1.
- The one-`handle` architecture check fails on three bad fixtures (second public method, no `handle`, sync `handle`) and passes the good one; the fixture tests were shown failing against a stub first.
- Spike answers (a), (b), (c) above; the hook test is in the suite.
- `sccache` is in use locally (`sccache --show-stats` counts the compiles).

**Assumed.**
- CI: `taiki-e/install-action@nextest` installs nextest on the runner, and the hook test passes on CI's Postgres 18 as it does on local Postgres 18. Not seen until CI runs on a push.
- `check` strips only the keys listed in `.env`; a variable exported in the shell by hand still reaches children.

**Unresolved.**
- Spec 10.2, single crate vs feature crates: recommendation above is one crate; the user decides.
- Architecture violations carry no line numbers: syn spans need proc-macro2's `span-locations` feature, another dependency. They name the file and item instead.
- `npm run check` failures fall back to the tool's last 10 lines; a parser comes when its output format is pinned down (M1, with the frontend checks).

## 2026-12-09: Renamed to FerrisKit, and no kit namespace inside the app

**Decision (user).** The Rust kit is called **FerrisKit**; "PHP ShipKit" stays the name of the PHP product it ports from. Like Laravel's PHP starter kits, the kit's code is plain app code with no namespace of its own: `shipkit:check` became `check` (in `src/console/check.rs`), its tests moved to `tests/check.rs` and `tests/model_hooks.rs`, and the docs to `docs/spec.md` and `docs/decisions.md`. Later commands follow suit: `ship`, `review`, `doctor`, `check:weakened` (was `shipkit:checks`), and `make:feature`/`make:action`/`make:query` in the framework's `make:` group.

## 2026-12-09: M1 decisions

**Decided (user).**
- **One crate** (spec 10.2), as spike (b) recommends.
- **TypeScript generator: ts-rs**, if the M1 spike shows it handles our props (jiff `Timestamp`, `Option`, nested structs, serde renames and skips). If it falls short, the comparison goes back to the user. It is a normal dependency because `#[derive(TS)]` sits on app structs; it costs compile time but nothing at runtime unless the generator runs.
- **Route helpers: generate them** from the app's route list into `resources/js/routes/`, the role Wayfinder plays in PHP ShipKit. No new dependency.
- **shadcn/ui: port PHP ShipKit's full set** (28 components, counted when porting) with its npm packages.


## 2026-12-09: M1 spike: ts-rs vs specta

**Tried.** The same props on both: a camelCase struct with a `u64` id, `Timestamp`, `Option<Timestamp>`, a `#[serde(skip)]` field, a snake_case unit enum, and a parent holding `Vec<RoleRow>` and `Option<String>`.
**Found.**
- Laravel's `Timestamp` is jiff **1.1** (`cargo tree -i jiff@1.1.0`). ts-rs 12's `jiff-impl` targets jiff 0.2, so it does not apply. A `Timestamp` field needs `#[ts(type = "string")]` (`"string | null"` for `Option`). Forgetting it is a **compile error** (`Timestamp: TS` not satisfied), not wrong output.
- ts-rs maps `u64` to `bigint` by default, which is wrong for JSON; `Config::new().with_large_int("number")` fixes it once for every id. Output otherwise matches what serde sends: renames, skip, enum strings, `Option<T>` as `T | null`.
- specta 2.0.0-rc.29 supports jiff 1 natively, but refuses to export `u64` at all (every model id would need an override). It also writes `Option<T>` fields as optional keys (`searchTerm?: string | null`), though serde always sends the key. It is a release candidate, with a 0.0.x TypeScript exporter.
- Both derives read `#[ts(..)]` attributes, so they cannot share a struct.
**Decision.** ts-rs 12 (default features), per the user's conditional approval. The generated file is excluded from the formatter, because ts-rs writes one type per line.

## 2026-12-09: M1 report

**Done** (one commit each, `laravel check` green):
- shadcn/ui: PHP ShipKit's 28 components, `cn()`, the hooks they import, `components.json`, and the theme tokens, with its npm packages at its version ranges. Reformatted to this app's style; lint passes with no overrides. Rendered on a scratch page in the browser, then removed.
- Typed props: `WelcomeProps` and `SharedProps` in `src/http/props/` replace `props!`. `laravel types:generate` writes `resources/js/types/generated.ts`; `SharedProps` types `usePage().props` through Inertia v3's `InertiaConfig.sharedPageProps` augmentation (`@inertiajs/core/types/types.d.ts`).
- Route helpers: `laravel routes:generate` reads `app.routes()` in-process (the same table `route:list` reads, `laravel-rust-0.2.0/src/foundation/commands.rs`), so no subprocess. Only handlers under `app::http::handlers` get helpers; closures, framework, view and Inertia routes are skipped. Each helper returns Inertia's `{ url, method }` and fills `{param}`, `{param?}`, and `{*wildcard}` through `resources/js/lib/route.ts`.
- Checks: `props_types_are_exported_to_typescript` (syn), `typescript_types_are_up_to_date` and `route_helpers_are_up_to_date` (each shown failing first), oxlint `react/forbid-elements` and `max-lines` proven by fixtures and `scripts/lint-rules.test.mjs`, and a `frontend-tests` step in `check` running `node --test`.

**Verified.** Each check was broken on purpose (a forgotten props type, a hand-edited route file, a raw `<button>` in `Welcome.tsx`, a loosened page limit) and `laravel check` or `npm test` named it with the fix; each was then reverted.

**Assumed.**
- `node --test` relies on Node's built-in type stripping (Node 24 here and in CI); `.ts` import extensions are allowed in `tsconfig.json` for it.
- oxlint's own `ignorePatterns` win over `--no-ignore`, so lint fixtures are un-ignored by the `LINT_FIXTURES` variable the test sets, read in `vite.config.ts`.
- The react oxlint plugin is enabled only in the override for app files, so `components/ui` keeps the default plugin set.

**Unresolved.**
- `check`'s lint summary is the last 10 lines of oxlint's graphical output: readable, but not one line per diagnostic as the Rust tools give. `vp check` has no JSON format for the whole run; a follow-up could run `vp lint --format=json` separately.
- No page links internally yet, so the route helpers are proven by tests, not by a page. AccessControl (M3) is their first user.
- Abilities in the UI and save-disabled-until-dirty checks wait for M3.

## 2026-12-09: M2 decisions

**Decided (user).**
- **Relationship invariants live in the Actions** (spec 10.3). Laravel Rust 0.2 runs no hooks on join-row writes (`docs/models.md`, "Which writes run hooks and events"), so "a protected role keeps its protected permissions" and "the last super admin keeps the role" are checked in `SyncRolePermissionsAction` and `SyncUserRolesAction`, inside their transaction with `lock_for_update()`. A `syn` check refuses `attach`, `detach`, `sync`, `toggle`, and `update_join_row` outside the feature's `actions.rs`. No database triggers: they would be Postgres-only SQL, write each rule twice, and lose the named error.
- **`proptest`** as a dev-dependency for the last-super-admin property test. `insta` waits for M3's payloads.
- **Postgres only** for the concurrency test. The app enables only `database-postgres`; MySQL support and a MySQL CI job are deferred.

## 2026-12-09: M2 report

AccessControl's domain is in `src/features/access_control/`: tables, models with hooks, `AccessControlError`, `Actor`, nine Actions, five Queries, the bootstrap and its seeder. A write-path check covers it, along with 63 tests in total. There is no HTTP yet (M3).

**Verified.**
- **Invariant tests fail first.** Each invariant test was shown failing before its hook or Action existed (`tests/access_control/invariants.rs`, `actions.rs`, `bootstrap.rs`).
- **Bootstrap-only protection is enforced at runtime.** A `creating` hook refuses `is_protected` outside `BootstrapAccessControlAction`'s task-local scope, so a `syn` check was not needed for it.
- **Last super admin, property test.** `tests/access_control/last_super_admin.rs` runs 48 random sequences of assign, remove, and delete against a model of the rules. Each operation is refused exactly when the model says it should be, and the test fails when the guard returns early.
- **Last super admin, concurrency.** `tests/access_control_concurrency.rs` covers all four interleavings of losing the role and deleting the user, with real commits on Postgres. The contender waits on the `super-admin` row lock, then gets `LastSuperAdminCannotBeRemoved`. The test fails when `lock_for_update()` is removed, and passed 20 runs in a row.
  - `#[laravel::test]` runs a test in one uncommitted transaction, so this test builds its own app on its own database, `ferriskit_concurrency`, through `app::testing::environment()`.
- **Write-path check.** `models_are_written_only_through_actions` named each deliberate break with its fix: a `.delete()` in a handler, a bulk `update!` on a query in an Action, and a `.sync()` in a Query.
- **Seeding.** `laravel db:seed access_control` creates 4 protected permissions, the protected `super-admin` role, and a protected admin. A second run changes nothing.
- **`laravel check` passes** after every commit.

**Decided while building (not asked; say if you want them changed).**
- **Queries take no `&Actor`.** Their results don't depend on who asks, so the parameter would be unused. The handler authorizes first (`.ai/rules/queries.md`).
- **No typed ids.** `u64` keys go straight into `sync` and `is_in`.
- **The bootstrap and its config check were built in step 4,** with the hooks, because bootstrap-only protection needed the bootstrap's scope to exist.
- **The User `deleting` hook runs the last-super-admin guard.** Its lock holds only inside the caller's transaction. That is safe because the write-path check keeps user deletes in Actions, and an Action owns the transaction. Laravel Rust 0.2 has no API to detect whether a transaction is open, so the hook cannot check this itself.
- **Join rows cascade on delete.** This is safe because a role or permission can be deleted only when unused, and deleting a user runs the guard (`.ai/rules/domain.md`).

**Assumed.**
- **CI's Postgres user can create databases.** `refresh_database` already needs this, but the concurrency test has not yet run in CI, because nothing is pushed.

**Unresolved.**
- **The domain-error renderer is deferred to M3.** `DomainError::invalid_input()` builds the field error, but Laravel Rust 0.2 has no public way to reuse its `InvalidInput` rendering from `errors.render`. M3 either renders `InvalidInput` from handlers or asks upstream for the hook.
- **`ProtectedPermissionCannotBeRemoved` is defined but never returned.** As in PHP, a protected role's protected permissions are silently re-added rather than refused. Either drop the variant or switch to refusing, which would need a UI decision in M3.
- **The write-path check matches by method name, not type.** A `.delete()` on any value outside `actions.rs` is refused. The app has no false positives today; `ALLOWED` takes an exception with its reason. Dispatching notifications, mail, or events outside Actions is not checked yet.
- **MySQL is not supported,** and there is no MySQL concurrency test (deferred by decision).

## 2026-12-09: Upgraded Laravel Rust 0.2.0 → 0.3.0

Followed the bundled `docs/upgrade.md`, v0.3.0 section.

**Applied.**
- **Unified database API.** Migrations now take `laravel::db::Transaction` instead of `AnyTransaction`. The `database-and-models` skill example was updated to match. Nothing else used the `Any*` types, `connection_for`, or `sqlx`.
- **Fallback workaround removed (optional cleanup).** 0.3 sends only `GET` and `HEAD` to the fallback, so `src/routes/web.rs` drops `.without_middleware::<PreventRequestForgery>()`. `src/routes/api.rs` keeps its own fallback, which takes the place of the new built-in JSON 404.

**Did not apply.** Nothing in the app or frontend checks for `419`. FerrisKit has no raw SQL with untyped `$1`. CSRF mismatches now return `403` with `X-CSRF-Error: token-mismatch`, which M3's Inertia pages must handle instead of `419` (`docs/inertia.md`, "Expired pages").

**Verified on 0.3.0.**
- `laravel check` passes, including `tests/model_hooks.rs`, which pins that hooks join the caller's transaction.
- The Postgres concurrency test passed 20 runs in a row on the new `tokio-postgres` driver.
- `route:list` shows the new `/api/{fallback}`.
- The docs for hooks, join-row writes, `lock_for_update`, and testing are unchanged from 0.2.0.

**Still missing in 0.3.0.** There is still no public API to reuse `InvalidInput`'s rendering from `errors.render`, and none to tell whether a transaction is open. The M2 report's unresolved items stand.

**Deployment note.** The server now closes idle connections after 75 seconds. Keep `SERVER_IDLE_TIMEOUT` above any proxy's upstream idle timeout.

## 2026-12-09: M3 decisions

**Decided (user).**
- **A minimal login and logout in M3.** Laravel Rust 0.3 has no auth pages (`docs/authentication.md`: login, registration, and logout routes are "up to your application"), and every AccessControl page needs a signed-in user. M4 adds registration, password reset, and email verification on top.
- **Pages live under `/settings/...`**, where PHP ShipKit moved them.
- **`insta`** as a dev-dependency (features `json`, `redactions`): one snapshot of each page's props, so a field that appears or disappears shows in review.
- **`ProtectedPermissionCannotBeRemoved` is dropped.** As in PHP, `SyncRolePermissionsAction` silently re-adds a protected role's protected permissions, and the page shows them checked and disabled.

**Found while planning.** Laravel Rust 0.3 exposes `Redirect::back().with_errors(InvalidInput)`, `.with_input(..)`, and `Request::wants_json()` (`laravel-rust-http/src/validation/responses.rs`), so one renderer per feature error turns a domain error into field errors. This resolves the M2 report's renderer item.

## 2026-12-09: M3 report

AccessControl is on screen. There is a minimal login and logout, a dashboard, and four pages under `/settings`: roles, permissions, a role's permissions, and users. Each page has typed props carrying its abilities, an insta snapshot, and feature tests ported from PHP. Five new `syn` checks cover the delivery layer. The suite has 128 tests, and `laravel check` passes after every commit.

**Verified.**
- **Tests fail first.** Each page's tests failed with its routes removed, then passed with them in place: 9 permissions, 6 role permissions, and 9 users tests. Roles and login were shown the same way when they were built.
- **Delivery checks.** Each was proven on fixtures in `tests/architecture/fixtures/delivery/`, then broken on purpose in the real source. `laravel check` named every break and its fix:
  - an Action called before `authorize` in `roles::store`;
  - `SUPER_ADMIN` in `RolePolicy::create`;
  - an unregistered `AccessControlError`;
  - an unlisted `ArchiveRoleAction`;
  - an `api_token` field in `AuthUser`.

  A model held in props and an `index` without `PaginationProps` are covered by fixtures only: breaking either in real code would not compile first.
- **Domain errors over HTTP.** An Inertia form gets a redirect back with the error on its field. JSON gets a 422 with the same `{message, errors}` shape as validation. An expired CSRF token gets a 303 back with a status (`role_pages.rs`).
- **The browser walk** (verify-app, against `npm run dev` after `migrate:fresh --seed`):
  - **Signed in as the admin:**
    - created, renamed, and deleted roles and permissions, each with a toast;
    - a duplicate role name shows a field error in the dialog;
    - deleting a role in use shows its error in the delete dialog;
    - on `super-admin`'s permissions page, protected permissions are checked, disabled, and marked "Always granted";
    - Save stays disabled until a box changes;
    - removing the admin's own `super-admin` shows "The last super admin cannot be removed." on `roles`;
    - the role filter narrows the user list.
  - **Signed in as a user whose role grants only `assign roles`:**
    - only Users appears under Settings;
    - `/settings/roles` and `/settings/permissions` return 403;
    - giving themself `super-admin` is refused on `roles`.
  - **The console had no errors** except the two 403s requested on purpose.
- **Login throttling** is keyed on email and IP, 5 attempts a minute (`sessions::store`), matching PHP.

**Decided while building (not asked; say if you want them changed).**
- **Writes redirect back, not to the index.** PHP redirects to the index; `Redirect::back()` keeps the page's search and page number.
- **Abilities are computed once per page,** not per row. Every AccessControl ability depends only on permissions, so the policies take no record. Protected rows hide rename and delete in the page, and the hooks refuse them anyway.
- **The users page sends no `can`.** Its only ability, `assign roles`, is the one the page requires.
- **One Query per page.** `AssignablePermissionListQuery` takes the role and returns `RolePermissions`, the ids the role grants plus the full list. `UserRoleListQuery` returns `UserRoles`, the page of users plus every role. This keeps "one Action or Query per handler" true without exceptions.
- **Replace-the-list inputs use `present`,** and a role filter that doesn't decode is dropped (see "Users page filters and list inputs" above).
- **Pending insta snapshots (`*.snap.new`) are git-ignored.**
- **verify-app reuses a running `npm run dev`.** The app links to `APP_URL` on port 8000, so a second server on another port would send the browser back to the first one.

**Assumed.**
- **The rule-file check reads names in backticks anywhere in the file.** A name mentioned only in the invariants table counts as listed.

**Unresolved.**
- **"Save disabled until dirty" and "gate on abilities" are review-only in the frontend.** No oxlint rule expresses either; the snapshots pin the abilities the server sends.
- **The browser pane didn't send `cmd+a`, and once Return didn't submit the rename dialog.** Clicking Save worked, and Return submitted every other dialog. This is not reproduced outside the pane's automation.
- **The handler check matches by name.** It counts `.handle(..)` calls on a value whose type name ends in `Action` or `Query`, and treats any `.authorize(..)` as authorization. A use case reached through a helper function would not be seen.
- **The M2 report's other unresolved items stand.** These are the write check matching by method name, and no MySQL.

## 2026-12-09: M4 decisions

**Decided (user).**
- **Registration is open by default,** as in PHP ShipKit. A new account holds no role, so it sees only the dashboard and its own settings. To close it, an app removes the routes.
- **Email verification is required.** `User` derives `MustVerifyEmail`. The dashboard and every `/settings` page except the profile sit behind `RequireVerifiedEmail`; the profile, including closing the account, stays reachable so a mistyped email can be fixed or the account closed, as in Laravel's PHP starter kits. (The plan first put deletion behind verification; the browser walk showed the page offering a Delete button that then bounced to the notice.) Seeded and factory users are verified.
- **No password-confirm gate.** Laravel Rust 0.3 has none (PHP's `password.confirm`). Changing the password and deleting the account each ask for the current password in the same form, with the framework's `current_password` rule.
- **Two settings pages: Profile and Security.** Tokens, connected apps, two-factor, passkeys, and Appearance stay out (spec §8).

**Found while planning.**
- **Mostly built in.** Laravel Rust 0.3 provides the password-reset broker (`Passwords<User>`, `passwords.md`), signed verification links (`EmailVerification<User>`, `verification.md`), and `Auth::update_password`, which logs out the user's other sessions (`authentication.md`). The users table already has `email_verified_at` and `remember_token`, so M4 needs no migration.
- **There is no `register` page kind** (the kinds are `login`, `home`, `reset_password`, `verification_notice`, `verify_email`).
- **The `log` mailer is the local default;** there is no SMTP mailer.
- **Framework-owned writes stay in the framework.** `Passwords::reset`, `EmailVerification::verify`, and `Auth::update_password` write the user themselves. Wrapping each in an Action would only forward the call, so handlers call them directly (reversed on 2026-12-22, see "From the security review": they write by id, so each needs a lock). Every other account write is an Action in `src/features/accounts/`.

## 2026-12-09: M4 report

The account lifecycle is on screen: register, verify the email, forgot and reset the password, and the Profile and Password settings pages, with account deletion. `src/features/accounts/` holds three Actions and `UserPolicy`; the framework's own writes (reset, verify, password change) are called from handlers. The suite has 170 tests, and `laravel check` passes after every commit.

**Verified.**
- **Tests fail first.** Each step's tests failed before its routes existed (8 verification, 6 registration, 7 reset, 12 profile, 6 password), then passed. The two bugs below each got a failing test before the fix.
- **The guest allowlist.** The `handlers_guest.rs` fixture failed before `ALLOWED_WITHOUT_AUTHORIZE` existed. With it, `registrations::store` passes and a second unauthorized handler in the same file is still refused.
- **The checks caught two misses.** The props check refused a `token` field in `ResetPasswordProps` (the page now reads the token from its URL), and the rule-file check refused `accounts.md` until it named `UpdateProfileAction` and `DeleteAccountAction`.
- **Other devices are signed out.** A test signs in twice through `/login`; after a password change the changing session stays in and the other is sent to `/login` (`tests/accounts/password.rs`).
- **The browser walk** (against `npm run dev`):
  - Login shows "Forgot password?" and "Sign up"; a signed-in user opening `/register` lands on the dashboard.
  - Registering lands on the verification notice. Unverified, `/dashboard` and `/settings/password` go to the notice; the profile opens, with the unverified note.
  - Renaming shows a toast. Deleting with a wrong password shows the error in the dialog; the right one signs out at `/`.
  - A reset link with a bogus token shows "This password reset token is invalid." on email, so the page sends the token from its URL.
  - Forgot password for an unknown email shows the same status message.
  - The seeded admin sees no Delete account button; a wrong current password shows its error and clears the fields.
  - The console had no errors from these pages (all logged errors predate the walk: the M3 403s and dev-server restarts).
- **Two bugs found walking it, both fixed with tests:**
  - Delete account was offered to an unverified user, but `DELETE` sat behind `RequireVerifiedEmail` and bounced to the notice. It now sits with the profile's other routes, as in Laravel's PHP starter kits (`f31f032`).
  - `ProfileEditProps.name` overwrote the shared app `name`, so the sidebar showed the user's name. The page now reads the account from `auth.user` (`13a8777`), and `props.md` says why.

**Decided while building (not asked; say if you want them changed).**
- **The settings page is "Password", not "Security".** It holds only the password change; Security would promise two-factor and sessions, which are out of scope.
- **Registration and reset sign the user in.** After registering the user lands on the verification notice; after a reset, on the dashboard (`passwords.md` shows both this and sending to login).
- **Throttles:** register and forgot password 5 a minute, verification resend and link 6, password change 6.
- **Refusal tests sign in through `/login`.** `acting_as` sets the request's user without a session, so `assert_authenticated_as` can't see it.
- **Profile and Password share a small nav** (`Settings/partials/account-nav.tsx`); the sidebar footer links to Settings.

**Assumed.**
- **The mailed links work end to end in the browser.** The walk could not read the `log` mailer's output: `npm run dev` runs in a terminal outside this app. The verify and reset flows are covered by feature tests reading the queued mailables, and verify-app now says where to find the links.

**Unresolved.**
- **Save stays enabled after a successful save** on the profile page, because Inertia's `isDirty` compares against the values at mount. The M3 dialogs close on success, so only this page shows it.
- **Shared-prop collisions are not checked.** A `syn` check could refuse a page props field named like a `SharedProps` field.
- **The earlier unresolved items stand:** the handler and write checks match by name, the frontend's "disabled until dirty" and "gate on abilities" are review-only, and MySQL is deferred.

## 2026-12-10: The Laravel React starter kit's app shell

**Decided (user).** The signed-in pages take the starter kit's shell, as PHP ShipKit has it: an inset sidebar that collapses to icons, breadcrumbs in the top bar, a user menu with Settings and Log out, and a Settings area with its own nav. Users, Roles, and Permissions move from the main sidebar into the Settings nav, each shown only when its ability is true. The theme switcher is a light, dark, and system toggle in the sidebar footer, not an Appearance page.

**Decided while building.** Layouts are persistent and applied by component name in `app.tsx`, as in the kit. The sidebar's open state is read in the browser from the `sidebar_state` cookie the sidebar already writes, so the server shares nothing new and needs no cookie exception. A short script in `resources/views/app.html` applies the dark class before paint.

**Verified** in the browser as the admin and as a user whose role grants only `assign roles`: collapse survives a reload, the theme applies and persists, the user menu works, breadcrumbs (including "Roles › super-admin"), the Settings nav's gating and highlight, and the mobile sheet; no console errors.


## 2026-12-22: Laravel Rust 0.4.0 and the ShipKit port

**Decided (user).** Take Laravel Rust's updates, and bring over everything good in PHP ShipKit.

**Laravel Rust 0.4.0.** The upgrade also took the starter's own changes: the new Welcome page, the updated skills, `.npmrc` with `ignore-scripts`, Dependabot. Left out: the starter's `ai-sdk` skill and `APP_LOCALE` settings, which the 0.4.0 docs do not describe, and its renamed session, cache, and job migrations, which would break an existing database. "Remember me" cookies from before the upgrade stop working, so those users log in again.

**Every model is keyed by a UUID**, as in ShipKit. The create migrations changed, so a database made before this needs `migrate:fresh`, which erases it.

**Resetting a password verifies the email**, because the emailed link proves the address.

**Security headers, a strong production password rule, and a slow-query log** (`SLOW_QUERIES_MS`, 500 by default) are ported. The headers and password rule are tested in `tests/production.rs`; nothing tests the slow-query log. ShipKit's lazy-loading guard needs no port: Laravel Rust never lazy-loads.

**The interface** takes ShipKit's theme tokens, `FormField`, `PasswordInput`, `FileDropzone`, `CopyButton`, `SkipLink`, the unsaved-changes guard, focus on the first invalid field, the theme reveal, and an error page with words for each status.

- **The design checks read the syntax tree** (`scripts/frontend-rules.mjs`, with the `typescript` package the app already has), where ShipKit's match text. So a comment or an attribute in another order cannot fool them.
- **Profile's Save now disables after saving** (`setDefaultsOnSuccess`), which settles an item left open in the M4 report.
- **Walked in the browser** on a separate database: the login error and its focus, the 404 page, Profile and role dialogs with unsaved changes, role permissions, and the light theme. The pane asks for reduced motion, so the theme's reveal animation was not seen running.

**The workflow commands** (`ship`, `review`, `review:audit`, `check:weakened`, `doctor`) and **flags** are ported. Every git, GitHub, and agent call goes through `laravel::process`, so `tests/workflow/` fakes them all. What differs from ShipKit:

- **The review is always two sessions**, one per axis, on Claude Code as on Codex, instead of one Claude session that starts sub-agents. Both runners then take the same prompt and give the same answer, and the sessions need no tool beyond reading files.
- **`check:weakened` protects what `enforcement.md` names**, files, folders, and test functions, where ShipKit's looks for test class names.
- **A flag needs a second value.** Laravel Rust, like Pennant, changes only the values it already stored, so a user checked later would miss a flag switched on for everyone. `released` holds those names, and each flag asks it.
- **`make:action` and `make:query` are new.** ShipKit scaffolds only the feature. A scaffolded use case panics with `todo!` and its test fails, so an unwritten one cannot ship.
- **`init`** names a new project: `.env`, `.env.example`, the package, and the database, as ShipKit's does. ShipKit's `verify` has no counterpart: the architecture tests run with every `cargo test`, so nothing has to check that they are registered.
- **Left out:** ShipKit's `approval_bypass_actors`, and its commands that install agent files, which FerrisKit commits.

**A test without `refresh_database` now has no database.** While writing the flag tests, `environment()` turned out to connect to the database in `.env`. The inserts failed on an old column type, so nothing was written, but on a current database they would have succeeded. `environment()` now names a database that does not exist until the test calls `on_database`.

**Skills, sub-agents, and CI** are ported: ten more skills, three sub-agent definitions, the review and review-audit workflows, a run of the suite with every flag on, `check:weakened` in CI, and a deploy job that calls a deploy hook only after every check passed. The audit runs only once a project sets `REVIEW_AUDIT=true`, because a repository that has never used `ship` would fail it on every push. `tests/agent_docs.rs` fails when guidance names a path or a check that does not exist; ShipKit has a similar test for its skills. `verify-app` now walks its own database on its own port.

## The JSON API and its tokens (2026-12-22)

ShipKit's v1 API is ported: register, login, logout, forgot and reset password, resend verification, current user, and tokens, plus the tokens page in Settings. The spec had left tokens for Laravel Rust 1.0; 0.4.0's `RequestGuard` made them possible now.

- **A bearer token is its row's id, encrypted with `APP_KEY`.** The framework's docs hash a random token with the `sha2` and `hex` crates, which are not direct dependencies, and adding one is the user's decision. Laravel's authenticated encryption (AES-256 with a MAC) needs neither: the table holds no secret at all, and a changed or invented token fails its signature. The cost is that `APP_KEY` can make tokens, as it can already forge sessions and signed links. To switch to hashes later, add a `token_hash` column and change `ApiToken::plain_text` and `ApiTokenByBearerQuery`; no caller changes.
- **Revoking deletes the row.** ShipKit marks it revoked because Passport does.
- **Verification links open in the browser.** ShipKit also verifies through an API route.
- **Login failures are counted together** for the web and the API, by email and IP.
- **Not ported then:** two-factor and passkeys, which needed crates. Both followed (below).

## MCP, channels, domains, emails, and browser tests (2026-12-22)

- **The MCP server is the app's own code**, not the framework's: upstream PR #1142 is still open, and the part a tool server needs is small. It speaks Streamable HTTP without sessions or server-sent events. When the framework ships its own, replace `src/http/mcp/server.rs` and keep the tools.
- **Resources and prompts** (the user's decision, 2026-12-22): one of each, `app://roles/{id}` and `review_access`. A role's permissions need `assign permissions`, as on the site, though `list_roles` shows how many there are to anyone who may view roles. Each role is listed as well as the template, because not every client fills in a template. Left out: public resources, subscriptions, streaming, files, and prompt arguments, until something needs them.
- **`make:mcp-tool` scaffolds a `Consequential` tool**, so one whose effect nobody considered asks for confirmation instead of acting at once. It writes only signed-in tools; a public one is rare enough to write by hand. Two limits are accepted. It finds its place in the source by text, and refuses when `APP` does not look as expected, because `syn` is only a development dependency. And its `authorize` is a `todo!()`: a panic answers every call with an error, and a default refusal would be easier to leave in by mistake.
- **Clients sign in through OAuth, or with an API token** when they cannot. ShipKit's personal tokens and app tokens are both Passport's; here they are two features, so an app's token never opens the API.
- **`/mcp` needs a verified email**, as the pages do; ShipKit's does not.
- **No tool changes who holds a role or what a role allows** (the user's decision, after the security review). ShipKit has both tools. An app answers its own confirmation, so one that a super admin connected, or text it read, could have made someone else a super admin for good.
- **A confirmation is a row in the cache**, bound to the user, tool, and exact arguments. ShipKit encrypts the same facts into the token.
- **The channel is in the log context**, set by one middleware, where ShipKit passes a `Channel` through every Action. The framework adds the context to every line, so the Actions keep their signatures.
- **Domains:** on the app's own domain the sidebar's Home link leads to the dashboard, because `/` redirects there.
- **Account emails** are the app's copies in `resources/views/vendor/laravel/auth/`. The subjects are the framework's.
- **The app serves its own fonts.** The starter's page linked `fonts.bunny.net`, and a stalled request there held up every page; the browser tests found it. Vite now fetches Instrument Sans while building, as ShipKit's does, and `fonts()` (`src/http/fonts.rs`) prints the tags, because the framework has no `@fonts`. A build therefore needs the network once; `node_modules/.cache` serves the next ones.
- **Browser tests drive Chrome with Node alone**, so Playwright is not a dependency. ShipKit's accessibility audit comes with Pest's browser plugin, which runs `axe-core`. Here `tests/browser/accessibility.mjs` checks the commonest faults with Chrome's own accessibility tree, and nothing installed. `axe-core` has far more rules, chiefly about ARIA attributes; adding it is the user's decision.

## An OAuth server for connected apps (2026-12-22)

The spec left this for Laravel Rust 1.0. It was built now because Claude and ChatGPT connect only through OAuth, and the goal is parity with ShipKit, which has Passport.

- **As small as the MCP specification allows:** the authorization code grant with PKCE, refresh tokens, self-registration, and one scope. Public clients only, so there are no client secrets to keep.
- **No new crate.** The framework keeps its SHA-256 private, so Postgres's `sha256()` checks the PKCE challenge. Everything else is encrypted with the framework's `crypt`, as API tokens are.
- **A used credential disconnects the app** (RFC 9700, 4.14.2), where Passport only refuses it. The cost: an assistant that refreshes twice at once must be approved again.
- **A bad request gets an error page, not a redirect** with an error, which RFC 9700 allows, because anyone may register an app.
- **Not built:** client ID metadata documents (this server would fetch addresses strangers name), a revocation endpoint (the user disconnects in Settings), and cleaning up apps nobody approved. Registration is limited to 10 a minute for each address.
- **Apps are answered only at trusted addresses** (`TRUSTED_APPS`), as ShipKit limits its redirect domains. Any site could otherwise register as "Claude" and show users a real approval page. claude.ai, chatgpt.com, and the user's own computer are always trusted, and so are the schemes of Cursor and VS Code, which only open a program there; ShipKit leaves those out until they are configured. The address is checked again at each approval, so apps registered before the list are covered.
- **Not reviewed by anyone else yet.** Have a person who knows OAuth read it before real users connect apps.

## Two-factor authentication (2026-12-22)

**Decided (user).** Add `hmac`, `sha1`, and `qrcode` for two-factor. `hmac` and `sha1` were already in the tree through the framework, so `qrcode` is the only new package, without its image and terminal renderers.

- **The code generator is the app's own** (`totp.rs`, about 40 lines), tested against RFC 6238's vectors, rather than a TOTP crate.
- **An authenticator has its own table**, not columns on `users`, so nothing that loads a user carries a secret.
- **Recovery codes are shown once**, like API tokens, and a used one is gone. ShipKit shows them again at any time and replaces a used one. Here the page says how many are left and makes new ones.
- **Setup happens on the page**, not in a dialog, and survives a reload in the same browser until it is confirmed or cancelled. Another browser starts its own.
- **A password reset asks for the code too**, because it signs the user in. Whoever reads the user's email still needs the phone.
- **Tries are counted per account, not per IP**, as in ShipKit. Someone who knows the password can therefore hold up the owner's sign-in for a minute at a time; counting per IP would let them guess from many.
- **The password is confirmed on a page of its own** (`/confirm-password`), for three hours, as in Laravel. The Password page keeps asking inside its form.
- **A new email asks for the current password in the profile form** (2026-12-22, from the security review), only once the email differs. The confirmation page would lose what was typed, and a rename is not worth a password.

**From the security review (2026-12-22).**

- **Turning two-factor on asks for the password in its form,** though the page was already confirmed. Signing out other browsers needs the password's text: the framework's only way is `Auth::update_password`, which stores a new hash of the same password (`authentication.md`, "Logging out other devices"). Deleting session rows would tie it to one session driver and miss "remember me" cookies.
- **Fifty codes a day, on top of five a minute.** Someone with the password can use them up, but the owner still has recovery codes and passkeys, and a password reset gives them back.
- **API tokens and app approvals sit behind the password page.** Someone who signs in while connecting an app types the password twice; counting a login as a confirmation would leave a fresh session open to whoever sits down next.
- **Turning two-factor on removes passkeys too** (the user's decision), against the first choice to keep them. Someone with only the password could have added one, and it asks for no code. Owners add theirs again.
- **A token cannot make another over the API** (the user's decision). `POST /api/v1/tokens` let a stolen token renew itself for good. A client logs in; a script's token is made on the site.
- **Resetting a password and ending what the old one let in are one transaction.** They were listeners of the framework's `PasswordReset`, whose errors are only logged, so a reset could look finished while tokens lived on. If it fails now, the password is unchanged and the user sees an error.
- **Owners are emailed about security changes** (the user's decision), one email with one line for each kind. An API login is left out, because an email for every login would soon go unread. The old address of a changed email is asked to reply, so `MAIL_FROM_ADDRESS` must be one somebody reads. So is an owner told that two-factor was turned on, because a reset would then ask for the intruder's code.
- **The framework's password and verification writes are called by Actions,** which lock the user and look again first. A request begun before a reset could otherwise put the old password back, and an old link could verify a new address. A request that lost that race gets a 401 or 403, not an explanation, because only an intruder or an unlucky double submit sees it.
- **Ending a reset link names the framework's cache key,** because `Passwords` has no call for it. A test fails if an upgrade changes the key.
- **One lock for every change to who may do what:** the super-admin role's row, which removing a super admin already took. Such changes are rare, and one lock cannot deadlock as several could.
- **Sessions are encrypted in code, not by a setting,** so no server can be left without it.
- **Trusted proxies are named in `TRUSTED_PROXIES`.** Trusting any would let a visitor invent an address for every guess, so `*` and `/0` stop the app from starting. Laravel Cloud's own is trusted by the framework.
- **An email's logins are limited to 100 an hour from everywhere,** besides the 5 a minute from one address. Someone with many addresses can therefore hold up the owner's password login. That is accepted, because the owner can still sign in with a passkey or by resetting the password, and without it they could guess without end.
- **App registrations nobody approved go after a week.** Approved ones stay after a disconnect, because assistants remember their id and would be refused.

## Passkeys (2026-12-22)

**Decided (user).** Add `webauthn-rs`. It is pure Rust and needs no OpenSSL or other system library, but adds 90 packages to `Cargo.lock`. Its licence is MPL-2.0, which asks that changes to its own files be published and nothing of the app's. Its feature `danger-allow-state-serialisation` is on because the state is kept in the server's cache; the danger it names is keeping it in the browser.

- **The state of a ceremony is in the cache, not the session,** so that taking it out is one atomic step and an answer sent twice at once is accepted once.
- **The device must keep the account with the passkey** (a discoverable credential), because the login page does not ask for an email. `webauthn-rs` leaves that open, so `StartPasskeyRegistrationAction` sets it. An old security key without room for accounts cannot be used.
- **No code after a passkey,** as in ShipKit: the device has already checked its owner.
- **A page of its own,** where ShipKit has one Security page, because a handler calls one use case.
- **No npm package.** Browsers read and write WebAuthn's JSON themselves. One that cannot is told so on the settings page and sees no button on the login page.
- **A password reset removes every passkey** (the user's decision, 2026-12-22, after the security review). They were kept at first, which let whoever had added one keep signing in. The cost: an owner who only forgot the password adds theirs again, and whoever reads the owner's email can remove them. The reset page says so.
- **A session remembers the passkey that opened it** and ends once that is gone. The framework signs out a user's other browsers only when given the password, which someone who confirmed with a passkey may not have typed, and it would end the password's sessions too. It costs one query for each request of such a browser.
- **The user names the passkey.** ShipKit guesses "Chrome on Mac" from the browser and shows the kind of device.
- **Not reviewed by anyone else yet**, and tried only with Chrome's virtual device, not with a phone, a security key, or Safari.

## Worktrees and the ship lock (2026-12-22)

Ported from what ShipKit gained the same day.

- **The lock is a file in the git directory all worktrees share**, locked with the standard library's `File::try_lock`. The operating system frees it when a ship is killed. A pull request pushes its own branch, so it does not wait.
- **A worktree's database sits beside the main one**, as `<database>_worktree_<name>`, on the server the main `.env` names. ShipKit uses SQLite files; FerrisKit is Postgres only. The commands that fill it are given its URL outright, whatever the shell or the main `.env` says, because one of them empties it. A worktree whose `.env` names the main database is refused.
- **`.env` is written last**, so its presence means the setup finished, and running again never empties a database in use.
- **`package.json` has a name.** Without one, npm writes the worktree's folder name into the lock file, and `ship` refuses the change.
- **Agents ship without being asked** (the user's decision, 2026-12-22, as in ShipKit). Each change is built in a worktree and pushed once every check is green, and the user reviews what is live. They still ask before a change a revert could not undo.
- **No setting for the production address**, which ShipKit has: nothing would read it but the agent.

## Readable destructive colours, and Escape after one keystroke (2026-12-22)

Ported from ShipKit's `30329c1`.

- **`--destructive-foreground` now means only text on `--destructive`.** It was the same red in both roles, so a destructive button had to use white over a see-through red in dark mode. Errors on the page use `--destructive`. The contrast check expected the old meaning, so its pair changed with it.
- **The check reads each class string**, where ShipKit's reads each line, so a wrapped list is judged whole.
- **Not ported from the same batch:** invite links and adding members, drafts of long forms, the dialog and date helpers, and the recipes skill. Each is new behaviour or has no page here that uses it yet.
