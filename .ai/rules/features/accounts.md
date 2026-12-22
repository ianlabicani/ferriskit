---
paths:
    - 'src/features/accounts/**'
    - 'src/http/handlers/registrations.rs'
    - 'src/http/handlers/password_resets.rs'
    - 'src/http/handlers/settings/profile.rs'
    - 'src/http/handlers/settings/password.rs'
    - 'src/http/handlers/email_verifications.rs'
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
| Anyone may register; a new account is unverified and holds no role | `RegisterUserAction`; `registrations::store` is one of the handler check's guest entries |
| Only the owner updates or deletes an account, and a protected account is never deleted | `UserPolicy` (identity checks, the one exception `.ai/rules/policies.md` allows) |
| A password reset verifies an unverified address, because only its owner could open the emailed link; a verified one keeps its time | `VerifyResetEmailAction` |
| A changed email is unverified until its new link is opened; a rename keeps verification | `UpdateProfileAction`; the handler sends the link |
| Closing an account needs the current password; a refusal leaves the user signed in to read it | `DeleteAccountAction` deletes before the handler logs out; the `User` `deleting` hook refuses the protected account and the last super admin |
| The profile page is reachable unverified, so a mistyped email can be fixed or the account closed | `src/routes/web.rs` |
| Framework-owned writes stay in the framework: the password reset, email verification, and a password change | `Passwords::reset`, `EmailVerification::verify`, `Auth::update_password`, called from handlers |

## Actions

`RegisterUserAction`, `UpdateProfileAction`, `VerifyResetEmailAction`, `DeleteAccountAction`.
