---
paths:
    - 'src/features/mailbox/**'
    - 'src/http/handlers/mailbox.rs'
    - 'tests/mailbox/**'
---

# Mailbox

A developer's inbox: with `MAIL_MAILER=mailbox`, every email the app sends is stored, and `/dev/mailbox` shows it with its links clickable. Code in `src/features/mailbox/`, tests in `tests/mailbox/`. It is a dev tool, not a feature users see.

## Rules

| Rule | Where |
| --- | --- |
| On only when `MAIL_MAILER=mailbox` and `APP_ENV` is `local` or `testing`; never staging or production, since anyone may read every reset link there | `is_enabled`, used by the mailer registration in `src/app.rs` and by `MailboxPolicy` |
| Selecting the mailer where it is not enabled fails to send rather than storing silently | `src/app.rs` registers the `mailbox` mailer only when enabled |
| Anyone may read it while enabled, guests too (reset links are read signed out); otherwise every page is a 404 | `MailboxPolicy::view_any` takes `Option<&User>` and answers `Access::deny_as_not_found` |
| The routes exist in every environment, so the generated route helpers never depend on one | `src/routes/web.rs` |

## Actions and Queries

`StoreMailboxMessageAction` (called by `MailboxTransport`), `MailboxMessageListQuery` (newest first, 25 a page).
