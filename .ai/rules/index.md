# Project rules index

Before planning or editing, find the rows whose globs match the file's path and read those rule files. Laravel Rust's own conventions are in `.agents/skills/`; these rules are FerrisKit's layer on top.

| Applies to | Rule file |
| --- | --- |
| `**` | `.ai/rules/branches.md` |
| `src/flags.rs`, `tests/flags.rs` | `.ai/rules/flags.md` |
| `src/features/*/actions.rs`, `src/features/*/queries.rs` | `.ai/rules/actions.md` |
| `tests/**`, `.ai/**` | `.ai/rules/enforcement.md` |
| `src/http/props/**`, `src/http/handlers/**`, `src/http/middleware/handle_inertia_requests.rs` | `.ai/rules/props.md` |
| `src/http/handlers/**` | `.ai/rules/handlers.md`, `.ai/rules/inputs.md` |
| `src/features/*/policies.rs` | `.ai/rules/policies.md` |
| `src/routes/api.rs`, `src/http/handlers/api/**`, `src/http/resources/**`, `src/http/guards.rs`, `tests/api_routes.rs` | `.ai/rules/api.md` |
| `src/http/mcp/**`, `src/http/resources/mcp.rs`, `src/routes/mcp.rs`, `tests/mcp/**` | `.ai/rules/mcp.md` |
| `src/routes/**` | `.ai/rules/routes.md` |
| `tests/**` | `.ai/rules/tests.md` |
| `resources/js/**`, `vite.config.ts`, `scripts/**` | `.ai/rules/js.md` |
| `resources/js/**`, `resources/css/**` | `.ai/rules/design.md` |
| `src/features/**`, `src/models/**`, `src/errors.rs` | `.ai/rules/domain.md` |
| `src/features/*/queries.rs` | `.ai/rules/queries.md` |
| `src/features/*/models.rs`, `src/models/**` | `.ai/rules/factories.md` |
| `database/migrations/**` | `.ai/rules/migrations.md` |
| `database/seeders/**` | `.ai/rules/seeders.md` |
| `src/features/access_control/**`, `src/models/user.rs`, `tests/access_control/**`, `tests/access_control_concurrency.rs` | `.ai/rules/features/access-control.md` |
| `src/features/accounts/**`, `src/http/handlers/{registrations,password_resets,email_verifications}.rs`, `src/http/handlers/settings/{profile,password,api_tokens}.rs`, `src/http/handlers/api/v1/**`, `src/http/{guards,login_limit}.rs`, `src/listeners/**`, `src/mail.rs`, `tests/accounts/**` | `.ai/rules/features/accounts.md` |
| `src/features/two_factor/**`, `src/http/{sign_in,password_confirmation}.rs`, `src/http/handlers/{two_factor_challenges,password_confirmations}.rs`, `src/http/handlers/settings/{two_factor,recovery_codes}.rs`, `src/http/handlers/api/v1/two_factor_challenges.rs`, `tests/two_factor/**`, `tests/two_factor_concurrency.rs` | `.ai/rules/features/two-factor.md` |
| `src/features/passkeys/**`, `src/http/handlers/{passkey_sessions,passkey_confirmations,passkey_endpoints}.rs`, `src/http/handlers/settings/passkeys.rs`, `src/http/passkey_session.rs`, `resources/js/lib/passkeys.ts`, `tests/passkeys/**`, `tests/passkeys_concurrency.rs` | `.ai/rules/features/passkeys.md` |
| `src/features/mailbox/**`, `src/http/handlers/mailbox.rs`, `tests/mailbox/**` | `.ai/rules/features/mailbox.md` |
| `src/features/connected_apps/**`, `src/http/handlers/oauth/**`, `src/http/handlers/settings/{ai_assistants,connected_apps}.rs`, `src/http/resources/oauth.rs`, `src/routes/oauth.rs`, `tests/connected_apps/**`, `tests/connected_apps_concurrency.rs` | `.ai/rules/features/connected-apps.md` |
