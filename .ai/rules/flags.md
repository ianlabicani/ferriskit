---
paths:
    - 'src/flags.rs'
    - 'tests/flags.rs'
---

# Flags

A **flag** switches merged work on or off without a deploy, so work that is not ready for users reaches the trunk switched off instead of waiting on a branch. Flags are Laravel's feature flags (`docs/feature-flags.md`), called flags here because a _feature_ is a module in `src/features/`.

## Declare it in `src/flags.rs`

```rust
/// The one-page checkout.
#[flag(name = "new-checkout")]
pub async fn new_checkout(_user: Option<&User>) -> laravel::Result<bool> {
    is_released("new-checkout").await
}
```

It starts off. `laravel flag new-checkout on` switches it on for everyone, including users who were never checked; `--user=<id>` switches it for one user, to try the work in production first. People switch flags; no handler or job does. To widen who gets it by default, add the condition beside `is_released`. `flags_start_off_and_are_tested` fails on a flag declared elsewhere, misnamed, that does not ask `is_released`, or that no test names.

## Check it

- **Rust:** `user.features().active(flags::new_checkout).await?`, in the handler, with the actor it already has. Actions and Queries never look one up.
- **Pages:** the shared `flags` prop says whether each flag is on for the visitor, by name: `flags['new-checkout']`.
- **Routes:** `RequireFeature::new(flags::new_checkout).otherwise(async || StatusCode::NOT_FOUND)`. Without `otherwise` it answers 400 and gives the page away. Hide its links the same way.

## Test both states

Test the work with the flag switched on (`user.features().activate(flags::new_checkout)`) and what users have today with it switched off explicitly (`deactivate`), never by relying on the default: CI's `Flags on` job runs the suite again with `FLAGS_ALL_ON=true`. Within one test, check again in a new `app.scope`, because a scope remembers what it already checked.

## Remove it

Once it is on for everyone and the work is done, remove it in its own increment: the function, the off path, and its tests. Then run `laravel feature:purge new-checkout` on each environment. `laravel doctor` warns about a flag older than `FLAGS_STALE_DAYS`.
