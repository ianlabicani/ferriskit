---
paths:
    - 'src/http/handlers/**'
---

# Handlers

The canonical handler is `src/http/handlers/settings/roles.rs`. Copy its shape.

## Authorize first, then call one Action or Query

Every handler that reaches a use case starts with `actor.user().authorize(Policy::ability, ()).await?` (or `&record` when the answer depends on it, as `UserPolicy` does), after reading only its extractors. Then it calls **one** Action or Query, then responds. A denial is a 403. **Checked** by `handlers_authorize_then_call_one_use_case` (`tests/architecture/`). If a page needs two reads, give it one Query that returns both, as `AssignablePermissionListQuery` returns `RolePermissions`.

```rust
pub async fn store(actor: Actor, Valid(input): Valid<StoreRole>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::create, ()).await?;

    CreateRoleAction.handle(&input.name).await?;

    inertia::flash("toast", Toast::success("Role created."))?;
    Ok(Redirect::back())
}
```

- Take `actor: Actor`, never `Actor::trusted` (checked by the writes check). Pass `&actor` to an Action that decides by who acts.
- Bind the record from the URL (`role: Role` on `/roles/{role}`): a missing one is a 404.
- Never catch a `DomainError`. `?` hands it to `domain_error::<T>`, registered in `src/app.rs`, which redirects back with the error on its field, or answers 422 JSON. **Checked** by `domain_errors_are_rendered`.
- After a write, flash a `Toast` and `Redirect::back()`, so the page keeps its search and page number.

## Guest handlers are named, with their reason

A handler a guest reaches has no user to authorize, so it is refused by the check above unless `ALLOWED_WITHOUT_AUTHORIZE` in `tests/architecture/delivery.rs` names its file, function, and reason. Today those are `registrations::store`, `password_resets::update`, whose emailed token is its authorization, their API counterparts with `sessions::store`, which checks the password, and both `two_factor_challenges::store`, which follow it. Before adding one, ask whether the route belongs behind `Authenticate`; a signed-in handler always has a policy to ask. Guest routes sit under `RedirectIfAuthenticated` with a `Throttle`.

A framework-owned write (`Passwords::reset`, `EmailVerification::verify`, `Auth::update_password`) writes by id, whatever changed since the request began, so an Action calls it, under a lock on the user (`.ai/rules/features/accounts.md`).

## Stay resource-shaped

Use the CRUD verbs (`index`, `store`, `update`, `destroy`, `edit`). An operation on a part of a record is a sub-resource module: `roles/permissions.rs` (`edit`, `update`), `users/roles.rs` (`update`).

## Send a page of a list

An `index` handler's Query returns a `Paginator` with `.with_query_string()`, and the props carry `PaginationProps::from(&page)` and the filters it rendered with. **Checked** by the same check (an `index` without `PaginationProps`).

## Compute abilities with the policy you authorize with

A page's `can` prop is a struct of booleans named for the policy abilities: `user.can(RolePolicy::update, ()).await?`. AccessControl's abilities depend only on permissions, so they are computed once per page, not per row. Never recompute a rule from permission names in a handler or the page.
