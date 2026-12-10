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

For the shell: collapse the sidebar with the header's toggle and reload (it stays collapsed); switch light, dark, and system in the sidebar footer and reload (no light flash in dark); open the user menu (Settings, Log out); check the breadcrumbs and the Settings nav's highlight; at mobile width (`resize_window` preset `mobile`, then `desktop`) the sidebar opens as a sheet.

For accounts (open a private window or log out first; the local mailer is `log`, so links appear in the `npm run dev` output, readable with `preview_logs` or the user's terminal):

- **Register** at `/register` with a new address: you land on the verification notice. Copy the `/verify-email/{id}/{hash}` link from the log and open it: the dashboard, with "Your email is verified."
- **Forgot password** from the login page: the status message shows. Open the `/reset-password/{token}` link from the log, set a new password: you are signed in. Log out and back in with it.
- **Profile** (Settings in the sidebar footer): rename (toast, still verified); change the email (it becomes unverified and `/dashboard` sends you to the notice); verify again from the log.
- **Password** (the nav on Profile): a wrong current password shows its error; a right one shows a toast.
- **Delete account**: a wrong password shows its error; the right one signs you out at `/`. As the admin, the Delete account button is absent (the protected account).

## Report

Say which steps you walked, which you could not, and every console error with its page.
