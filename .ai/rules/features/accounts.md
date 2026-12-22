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
    - 'src/listeners/**'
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
| A password reset verifies an unverified address, because only its owner could open the emailed link; a verified one keeps its time | `VerifyResetEmailAction` |
| A changed email is unverified until its new link is opened; a rename keeps verification | `UpdateProfileAction`; the handler sends the link |
| A new email needs the current password, since whoever opens its mail can reset the password; a rename does not | `UpdateProfile::rules` in `settings/profile.rs` |
| No connected app or API token can change the email, since that would let it reset the password | `update_my_profile` takes only a name (`tests/mcp/tools.rs`) |
| Every page that checks the password limits the guesses, the profile and deleting the account included | `Throttle` in `src/routes/web.rs` |
| Closing an account needs the current password; a refusal leaves the user signed in to read it | `DeleteAccountAction` deletes before the handler logs out; the `User` `deleting` hook refuses the protected account and the last super admin |
| The profile page is reachable unverified, so a mistyped email can be fixed or the account closed | `src/routes/web.rs` |
| Framework-owned writes stay in the framework: the password reset, email verification, and a password change | `Passwords::reset`, `EmailVerification::verify`, `Auth::update_password`, called from handlers |
| The database holds nothing that signs in: a bearer token is the row's id, encrypted and signed with `APP_KEY` | `ApiToken::plain_text`, `ApiTokenByBearerQuery` |
| Making a token on the site needs the password again, because it outlives the browser; revoking one does not | `require_password_confirmation` in `src/routes/web.rs` |
| A bearer token is shown once, when it is created | `IssuedTokenResource`, and the `newApiToken` flash |
| An expired or revoked token signs nobody in | `ApiTokenByBearerQuery` |
| A user sees and revokes only their own tokens; another's looks missing | `ApiTokenListQuery`, `RevokeApiTokenAction` |
| A password reset revokes every token, because whoever knew the old password may have made one | `revoke_api_tokens` in `src/listeners/mod.rs`. Changing a known password keeps them |
| Turning on two-factor revokes every token too, because the password alone had earned them | `revoke_api_tokens_for_two_factor` in `src/listeners/mod.rs` |
| A right password earns an account with two-factor on a challenge, not a token (`.ai/rules/features/two-factor.md`) | `LoginApiUserAction`, `CompleteApiLoginAction` |
| An API login takes as long for an unknown email as for a wrong password | `LoginApiUserAction` |

Rotating `APP_KEY` ends every API token, unless the old key stays in `APP_PREVIOUS_KEYS`. Anyone with the key can make a token, as they can already forge a session.

## Actions

`RegisterUserAction`, `UpdateProfileAction`, `VerifyResetEmailAction`, `DeleteAccountAction`; `CreateApiTokenAction`, `LoginApiUserAction`, `CompleteApiLoginAction`, `RegisterApiUserAction`, `RevokeApiTokenAction`, `RevokeAllApiTokensAction`, `RecordApiTokenUseAction`.

## Queries

`ApiTokenListQuery` (25 a page), `ApiTokenByBearerQuery` (the token and its owner).
