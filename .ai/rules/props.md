---
paths:
    - 'src/http/props/**'
    - 'src/http/handlers/**'
    - 'src/http/middleware/handle_inertia_requests.rs'
---

# Props

## Send typed structs, never maps

Every Inertia page renders a props struct from `src/http/props/`: `inertia::render("Welcome", WelcomeProps { .. })`. Shared props are `SharedProps`, returned by `HandleInertiaRequests::share` through `.into_props()?`. Never use `props!` or `serde_json::json!` for page data: the TypeScript side could not see it.

```rust
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoleIndexProps {
    pub roles: Vec<RoleRow>,
}
```

- Derive `Serialize` and `ts_rs::TS`; name a page's props `{Page}Props`.
- List every field the page receives. Never send a model itself: a new column would leak to the browser without anyone deciding to. Build a row `From<&Model>` instead. Never send a field named like a secret (`password`, `token`, `secret`, `remember`). **Checked** by `props_hold_no_models_or_secrets`.
- Dates are `Timestamp`, which serializes as RFC 3339; mark the field `#[ts(type = "string")]` (`"string | null"` for an `Option`). Forgetting it is a compile error.
- Ids are `Uuid` and arrive as strings. A count is a number (`typescript()` maps large ints to `number`).

## Export every props type and regenerate

Add each new struct or enum deriving `TS` to `typescript()` in `src/http/props/mod.rs`, then run `laravel types:generate`. **Checked** by `props_types_are_exported_to_typescript` in `tests/architecture/` (a type missing from `typescript()`) and `typescript_types_are_up_to_date` in `tests/generated.rs` (a stale `generated.ts`).

## Never reuse a shared prop's name

A page's props merge over the shared ones (`SharedProps`: `name`, `auth`, `status`, `errors`, `flash`, `head`), and the page's win. A page field named `name` replaced the app name on the profile page. Read the signed-in user from `auth.user`; never copy it into page props. Not checked; the page's snapshot shows a collision.

## Send abilities, pagination, and filters as typed props

- A page's `can` is `{Page}Abilities` (`RoleAbilities { create, update, delete, assign_permissions }`); navigation's is `NavigationAbilities` in `SharedProps.auth.can`. Each bool comes from `user.can(Policy::ability, ())` (or `request.can` in `share`). Permission names never reach the browser.
- A list page sends its rows, `pagination: PaginationProps`, and the filters it rendered with (`SearchFilters`, or the feature's own such as `UserFilters`).
- Errors and the toast flash are shared props the framework fills: `errors` from validation and domain errors, `flash.toast` from `inertia::flash("toast", Toast::success(..))`.
