---
paths:
    - 'src/routes/**'
---

# Routes

## Authenticate on the route, authorize in the handler

Signed-in routes sit in a group under `Authenticate`; the login routes under `RedirectIfAuthenticated`. Never add permission middleware: the handler's policy call is the one place access is decided.

## Name URLs for the resource, never the audience

`/settings/roles`, not `/admin/roles`. What protects a page is the route's authentication, the handler's policy, and the abilities the page gets. **Checked**, for routes and page folders, by `routes_and_pages_are_named_for_the_resource_not_the_audience`; add your project's own role names to its list.

## Put each route on its domain

`PUBLIC_DOMAIN` and `APP_DOMAIN` may split the site (`src/config/domains.rs`). A page for visitors goes in the public group, everything else in the app's.

## Point routes at handlers and regenerate

Register handler functions, never closures with logic. After changing a route, run `laravel routes:generate` and commit `resources/js/routes/`; `route_helpers_are_up_to_date` fails on a stale copy.
