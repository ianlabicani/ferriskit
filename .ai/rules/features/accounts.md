---
paths:
    - 'src/features/accounts/**'
    - 'src/http/handlers/registrations.rs'
    - 'tests/accounts/**'
---

# Accounts

A user's own account: signing up, verifying the email, resetting a password, and their profile. Code in `src/features/accounts/`, tests in `tests/accounts/`. Roles and who may manage them are AccessControl's (`.ai/rules/features/access-control.md`).

## Vocabulary

- **Account**: a `User` as its owner sees it.
- **Verified**: `email_verified_at` is set. `RequireVerifiedEmail` keeps unverified users out of the dashboard and settings.

## Rules

| Rule | Where |
| --- | --- |
| Anyone may register; a new account is unverified and holds no role | `RegisterUserAction`; `registrations::store` is the handler check's one guest entry |
| Framework-owned writes stay in the framework: the password reset, email verification, and a password change | `Passwords::reset`, `EmailVerification::verify`, `Auth::update_password`, called from handlers |

## Actions

`RegisterUserAction`.
