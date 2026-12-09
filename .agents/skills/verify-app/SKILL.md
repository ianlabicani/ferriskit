---
name: verify-app
description: Start FerrisKit, sign in as the seeded super admin in the browser pane, and walk every page a change touches, checking the console. Use after changing a page, a handler, or shared props, before calling the work done.
---

# Verify the app in a browser

Tests prove the server's answers. This walk proves the pages use them: links, dialogs, toasts, disabled buttons, and a clean console.

## Start it

1. `laravel migrate:fresh --seed` resets the **local** database and seeds the super admin. Locally that is `admin@example.com` / `password` (`src/config/access_control.rs`; production refuses to seed without `SUPER_ADMIN_EMAIL` and `SUPER_ADMIN_PASSWORD`). Never run it against a database you didn't create for development.
2. If `npm run dev` is already running (something listens on port 8000), use it: it rebuilds on every change. Otherwise `npm run build`, then start the `ferriskit` configuration in `.claude/launch.json` with the browser pane's `preview_start`. The app links to `APP_URL` (port 8000), so don't serve a second copy on another port.

## Walk it

Sign in at `/login`, and wait for the dashboard before opening another URL: a navigation that races the login lands back on `/login`. For each page the change touches, do what a user would, and after each step read the console (`read_console_messages`, errors only). For AccessControl:

- **Roles** (`/settings/roles`): create, rename, delete a role; try to delete `super-admin` and see the field error in the dialog; search, then page.
- **Role permissions** (KeyRound on a row): protected permissions on `super-admin` are checked and disabled; Save stays disabled until a box changes; save shows a toast.
- **Permissions** (`/settings/permissions`): create, rename, delete; deleting one a role grants shows the error.
- **Users** (`/settings/users`): filter by role, search, open a user's roles and save; removing the admin's own `super-admin` shows the error on `roles`.
- **With fewer permissions**: the seeder also creates `test@example.com` (password `password`) with no roles. As the admin, give them a role that grants only `assign roles`, sign in as them, and see only Users under Settings, a 403 on `/settings/roles` and `/settings/permissions`, and a refusal when they try to give themself `super-admin`.

## Report

Say which steps you walked, which you could not, and every console error with its page.
