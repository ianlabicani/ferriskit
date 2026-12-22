---
paths:
    - 'src/features/connected_apps/**'
    - 'src/http/handlers/oauth/**'
    - 'src/http/handlers/settings/ai_assistants.rs'
    - 'src/http/handlers/settings/connected_apps.rs'
    - 'src/http/resources/oauth.rs'
    - 'src/routes/oauth.rs'
    - 'tests/connected_apps/**'
    - 'tests/connected_apps_concurrency.rs'
---

# Connected apps

FerrisKit is an OAuth 2.1 authorization server for its own MCP tools, so an AI assistant can act as a user without ever seeing their password. Code in `src/features/connected_apps/`, tests in `tests/connected_apps/`. This is security code: change it only with a test that fails first, and read the RFC section named beside what you change.

## Vocabulary

- **App**: an `AppClient`, a program that registered itself. Its name is only what it calls itself.
- **Approval**: an `AppGrant`, one user letting one app act for them. A **connected app** is an app with an approval whose code was exchanged and that has not run out.
- **Code**: what the app is sent when a user approves. It trades it for an **access token** (an hour) and a **refresh token**.

## Rules

| Rule | Where |
| --- | --- |
| Any app may register, if it is answered at a trusted address; it gains nothing until a user approves it | `clients::store`, one of the handler check's guest entries |
| A trusted address is on the user's own computer, at claude.ai or chatgpt.com, or named in `TRUSTED_APPS`; taking a site off the list stops new approvals of its apps, not the ones users gave | `TrustedApps`, `RedirectUri::is_trusted`, asked again by `AppClient::may_redirect_to` |
| An app is answered only at an address it registered, exactly, except for the port of a program on the user's computer | `RedirectUri::matches`, `AppClientQuery`, `ApproveAppAction` |
| An address is `https`, on this computer, or an app's own scheme; one that two parsers could read differently is refused | `RedirectUri::parse` |
| A request that cannot be trusted is answered with an error page here, never by sending the user on | `authorizations::create` |
| Every request is protected by PKCE with S256 | `authorizations::create`, `IssueAppTokensAction` |
| Only a verified user approves an app, with a CSRF token, on a page no site can frame, after giving the password again | `src/routes/web.rs`, `add_security_headers` |
| A code works once, for five minutes, for the app that asked; a refresh token works once | `IssueAppTokensAction`, which locks the approval (`tests/connected_apps_concurrency.rs`) |
| A used code or refresh token that comes back disconnects the app, because someone copied it | `IssueAppTokensAction` |
| The database holds nothing that signs in: each credential is the approval's id, encrypted and signed with `APP_KEY`, and names its own kind | `AppGrant::code`, `access_token`, `refresh_token` |
| An access token opens `/mcp` only, never the API | `McpGuard` |
| A user sees and disconnects only their own apps; its tokens stop at once | `ConnectedAppListQuery`, `DisconnectAppAction` |
| A password reset, and turning on two-factor, disconnect every app | `disconnect_apps` in `src/listeners/mod.rs`, in the same transaction |
| A user holds 50 approvals at most; a new one replaces the oldest, so ending them all stays quick | `ApproveAppAction` |
| An app nobody approved within a week is forgotten; one that was ever approved (`approved_at`) stays, because it remembers its id | `DeleteUnapprovedAppClientsAction`, which locks each app and looks again, daily in `src/console/mod.rs`, so production must run the scheduler |
| Approvals that ran out are cleared away | `DeleteEndedAppGrantsAction`, daily |

Left out on purpose: client secrets, the password, implicit, device, and client-credentials grants, and any scope but `mcp:use`.

## Actions

`RegisterAppClientAction`, `DeleteUnapprovedAppClientsAction`, `DeleteEndedAppGrantsAction`, `ApproveAppAction`, `IssueAppTokensAction`, `RecordAppUseAction`, `DisconnectAppAction`, `DisconnectAllAppsAction`.

## Queries

`AppClientQuery` (by id and address), `AppGrantByAccessTokenQuery` (the approval and its user), `ConnectedAppListQuery` (each app once).
