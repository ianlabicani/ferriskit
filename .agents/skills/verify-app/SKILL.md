---
name: verify-app
description: Start FerrisKit, sign in as the seeded super admin in the browser pane, and walk every page a change touches, checking the console. Use after changing a page, a handler, or shared props, before calling the work done.
---

# Verify the app in a browser

Tests prove the server's answers. This walk proves the pages use them: links, dialogs, toasts, disabled buttons, and a clean console.

## Start it

The walk has its own database, `ferriskit_verify`, and port 8001, so it never touches the developer's data or their running server.

1. Create the database once: `psql postgres://postgres@127.0.0.1/postgres -c 'CREATE DATABASE ferriskit_verify'`. If Postgres needs other credentials, change the `ferriskit-verify` configuration in `.claude/launch.json` to match, without committing them.
2. `DATABASE_URL=postgres://postgres@127.0.0.1/ferriskit_verify cargo run -- migrate:fresh --seed` empties it and seeds the super admin, `admin@example.com` / `password`. Read the URL twice: `migrate:fresh` drops every table of the database it names.
3. `npm run build`, with no `public/hot` file left by a stopped `npm run dev`; it points pages at a Vite server that isn't there.
4. Start the `ferriskit-verify` configuration with the browser pane's `preview_start`. Without that tool, export the configuration's `env` and run `cargo run -- serve --port 8001`.

Email goes to `/dev/mailbox`, where its links can be clicked. Stop the server when done.

In a worktree, so that sessions can walk at the same time, skip those steps: its `.env` already names a database of its own, seeded with the same accounts. Run `npm run build`, start `APP_URL=http://localhost:<port> cargo run -- serve --port <port>` in the background on a free port, open that address, and stop it when done.

## Walk it

Sign in at `/login`, and wait for the dashboard before opening another URL: a navigation that races the login lands back on `/login`. For each page the change touches, do what a user would, and after each step read the console (`read_console_messages`, errors only). For AccessControl:

- **Roles** (`/settings/roles`): create, rename, delete a role; try to delete `super-admin` and see the field error in the dialog; search, then page.
- **Role permissions** (KeyRound on a row): protected permissions on `super-admin` are checked and disabled; Save stays disabled until a box changes; save shows a toast.
- **Permissions** (`/settings/permissions`): create, rename, delete; deleting one a role grants shows the error.
- **Users** (`/settings/users`): filter by role, search, open a user's roles and save; removing the admin's own `super-admin` shows the error on `roles`.
- **With fewer permissions**: the seeder also creates `test@example.com` (password `password`) with no roles. As the admin, give them a role that grants only `assign roles`, sign in as them, and see only Users under Settings, a 403 on `/settings/roles` and `/settings/permissions`, and a refusal when they try to give themself `super-admin`.

For the shell: collapse the sidebar with the header's toggle and reload (it stays collapsed); switch light, dark, and system in the sidebar footer and reload (no light flash in dark); open the user menu (Settings, Log out); check the breadcrumbs and the Settings nav's highlight; at mobile width (`resize_window` preset `mobile`, then `desktop`) the sidebar opens as a sheet.

For accounts (log out first; emails are in `/dev/mailbox`):

- **Register** at `/register` with a new address: you land on the verification notice. Open the link in its email: the dashboard, with "Your email is verified."
- **Forgot password** from the login page: the status message shows. Open the link in its email, set a new password: you are signed in. Log out and back in with it.
- **Profile** (Settings in the sidebar footer): rename (toast, still verified); change the email (it becomes unverified and `/dashboard` sends you to the notice); verify again from its email.
- **AI assistants** (`/settings/ai-assistants`): `npm run test:browser` connects, uses, and disconnects a test assistant; here, look at the page and copy the address.
- **API tokens** (Settings): create one and use it on `/api/v1/user`; revoke another and the new one's banner stays; revoke the new one, and its banner goes and the API answers 401.
- **Password** (the nav on Profile): a wrong current password shows its error; a right one shows a toast.
- **Delete account**: a wrong password shows its error; the right one signs you out at `/`. As the admin, the Delete account button is absent (the protected account).

## Prove it

- Drive the route a user hits, never a test-only endpoint or an Action.
- Show the action and what it left behind: the page after a reload, or the row in `ferriskit_verify`.
- For a business rule, show the refusal on its field and the record unchanged.
- Login allows 5 attempts a minute for one address, so sign in once per account.

## Report

Say which steps you walked, which you could not, and every console error with its page.

Two things about the browser pane itself: it refuses the clipboard, so Copy shows its error toast there, and a closing dialog can stay in the page, already `data-state="closed"`, until the pane draws its next frame.
