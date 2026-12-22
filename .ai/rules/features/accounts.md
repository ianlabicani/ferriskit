---
paths:
    - 'src/features/accounts/**'
    - 'src/http/handlers/registrations.rs'
    - 'src/http/handlers/password_resets.rs'
    - 'src/http/handlers/settings/profile.rs'
    - 'src/http/handlers/settings/password.rs'
    - 'src/http/handlers/email_verifications.rs'
    - 'src/http/handlers/settings/api_tokens.rs'
    - 'src/http/handlers/api/v1/**'
    - 'src/http/guards.rs'
    - 'src/http/login_limit.rs'
    - 'src/listeners/**'
    - 'src/mail.rs'
    - 'tests/accounts/**'
---

# Accounts

A user's own account: signing up, verifying the email, resetting a password, their profile, and their API tokens. Code in `src/features/accounts/`, tests in `tests/accounts/`. Roles and who may manage them are AccessControl's (`.ai/rules/features/access-control.md`).

## Vocabulary

- **Account**: a `User` as its owner sees it.
- **Verified**: `email_verified_at` is set. `RequireVerifiedEmail` keeps unverified users out of the dashboard and settings.
- **API token**: an `ApiToken`, which lets a script or device use the API as its owner until it expires (`API_TOKEN_LIFETIME_DAYS`) or is revoked, which deletes it. Its **bearer token** is what the client sends.

## Rules

| Rule | Where |
| --- | --- |
| Anyone may register; a new account is unverified and holds no role | `RegisterUserAction`; `registrations::store` is one of the handler check's guest entries |
| Only the owner updates or deletes an account, and a protected account is never deleted | `UserPolicy` (identity checks, the one exception `.ai/rules/policies.md` allows) |
| A password reset verifies the address its link was sent to, if it is still the account's; a verified one keeps its time | `ResetPasswordAction` |
| A changed email is unverified until its new link is opened, even if the old address was verified meanwhile; a rename keeps verification | `UpdateProfileAction` reads the user again under a lock; the handler sends the link. A rename gives no email, so it cannot bring an old one back |
| A verification link verifies only the address it was sent to, even if the email changes as it is opened | `VerifyEmailAction` |
| A new email needs the current password, since whoever opens its mail can reset the password; a rename does not | `UpdateProfile::rules` in `settings/profile.rs` |
| No connected app or API token can change the email, since that would let it reset the password | `update_my_profile` takes only a name (`tests/mcp/tools.rs`) |
| Every page that checks the password limits the guesses, the profile and deleting the account included | `Throttle` in `src/routes/web.rs` |
| Closing an account needs the current password; a refusal leaves the user signed in to read it | `DeleteAccountAction` deletes before the handler logs out; the `User` `deleting` hook refuses the protected account and the last super admin |
| The profile page is reachable unverified, so a mistyped email can be fixed or the account closed | `src/routes/web.rs` |
| Framework-owned writes stay in the framework: the password reset, email verification, and a password change | `Passwords::reset`, called by `ResetPasswordAction`; `EmailVerification::verify`, called by `VerifyEmailAction`; `Auth::update_password`, called by `ChangePasswordAction` and `ConfirmTwoFactorAction` |
| The database holds nothing that signs in: a bearer token is the row's id, encrypted and signed with `APP_KEY` | `ApiToken::plain_text`, `ApiTokenByBearerQuery` |
| Making a token needs the password: a login over the API, or the confirmed page on the site. A token cannot make another, or a stolen one would never run out. Revoking needs neither | `src/routes/api.rs` has no route for it; `require_password_confirmation` in `src/routes/web.rs` |
| A user holds 50 tokens at most; a new one replaces the oldest, so ending them all stays quick | `CreateApiTokenAction` |
| Nothing is done with a password that changed since it was checked: no token, approval, or passkey is given, and no password, email, two-factor setting, or account is changed, or a request begun before a reset would undo it | `User::lock_unless_password_changed`, which every such Action starts with; it answers 401 (`tests/accounts_concurrency.rs`) |
| A bearer token is shown once, when it is created | `IssuedTokenResource`, and the `newApiToken` flash |
| An expired or revoked token signs nobody in; expired ones are cleared away | `ApiTokenByBearerQuery`; `DeleteExpiredApiTokensAction`, daily in `src/console/mod.rs` |
| Changing the password ends an unused reset link | `ChangePasswordAction`, before the change |
| Stored sessions are encrypted, because they briefly hold a new token or recovery codes | `src/app.rs` sets it, whatever `.env` says |
| A user sees and revokes only their own tokens; another's looks missing | `ApiTokenListQuery`, `RevokeApiTokenAction` |
| A password reset, and turning on two-factor, revoke every token, because the password alone had earned them. All of it happens in one transaction or none does | the `at_dispatch` listeners of `PasswordNoLongerEnough` in `src/listeners/mod.rs`. Changing a known password keeps them |
| The owner is emailed about every change to how the account is signed in to or who acts for it, at a verified address only. A changed email is told to the old one | `tell` (`src/mail.rs`), called in the transaction that makes the change. A new way in, or a change to one, adds a `SecurityChange`. An API login is not told. What a reset cannot undo asks for a reply instead |
| The reset pages are open to signed-in users, whom that email sends there | `src/routes/web.rs` |
| The password changes ten times an hour at most, because each change ends the owner's unused reset link | `Throttle` in `src/routes/web.rs` |
| A right password earns an account with two-factor on a challenge, not a token (`.ai/rules/features/two-factor.md`) | `LoginApiUserAction`, `CompleteApiLoginAction` |
| Failed logins are limited to 5 a minute for an email from one address, and all tries for an email to 100 an hour from everywhere | `LoginLimit`, shared by the web and the API |
| An API login takes as long for an unknown email as for a wrong password | `LoginApiUserAction` |

Rotating `APP_KEY` ends every API token, unless the old key stays in `APP_PREVIOUS_KEYS`. Anyone with the key can make a token, as they can already forge a session.

## Actions

`RegisterUserAction`, `UpdateProfileAction`, `ResetPasswordAction`, `ChangePasswordAction`, `VerifyEmailAction`, `DeleteAccountAction`; `CreateApiTokenAction`, `MakeApiTokenAction`, `LoginApiUserAction`, `CompleteApiLoginAction`, `RegisterApiUserAction`, `RevokeApiTokenAction`, `RevokeAllApiTokensAction`, `DeleteExpiredApiTokensAction`, `RecordApiTokenUseAction`.

## Queries

`ApiTokenListQuery` (25 a page), `ApiTokenByBearerQuery` (the token and its owner).
