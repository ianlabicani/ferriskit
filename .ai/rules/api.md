---
paths:
    - 'src/routes/api.rs'
    - 'src/http/handlers/api/**'
    - 'src/http/resources/**'
    - 'src/http/guards.rs'
    - 'tests/api_routes.rs'
---

# JSON API

Every rule in `.ai/rules/handlers.md` and `.ai/rules/inputs.md` holds here too: authorize first, then one Action or Query, the same ones the pages call. The canonical handler is `src/http/handlers/api/v1/tokens.rs`.

## Version the URL and the module together

A route is `/api/v1/..`, and its handler is in `src/http/handlers/api/v1/`. A change that breaks a client goes in a new version beside the old one; adding a field does not break one.

## Sign in with a bearer token, or say a guest may enter

Signed-in routes sit under `Authenticate::via::<ApiTokenGuard>()`. Guest routes sit under the same with `.optional()`, which the framework needs to resolve a user without a session. A bad token makes a guest, not an error, so a client whose token expired can still log in.

A login answers 201 with a token, or 202 with a `challenge_token` when the account has two-factor on; `POST /api/v1/two-factor-challenge` trades that and a `code` or `recovery_code` for the token.

`Auth::login`, `attempt`, and `validate` need a session, so they fail on these routes.

## Throttle every change

Put a `Throttle` on every route that isn't a `GET`, after the guard so it counts by user. **Checked** by `every_api_route_that_changes_something_is_throttled`. Login tries are counted by `LoginLimit`, shared with the web login, before the password is checked.

## Find records through the actor

Take `Params<Uuid>`, never a model, and let the Action or Query look among the actor's own records, as `RevokeApiTokenAction` does. Another user's record must look missing (404), not forbidden. **Checked** by `api_handlers_bind_no_models`.

## Answer with a resource

A response is a struct in `src/http/resources/`: every field listed, no model, no secret. Fields are `snake_case`, times are RFC 3339. A list is a `PageResource`. Creating answers 201 (`Created`), deleting 204 (`NoContent`). **Checked** by `props_hold_no_models_or_secrets`; the one secret that leaves is named in `ALLOWED_SECRETS`.
