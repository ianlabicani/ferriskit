---
paths:
    - 'src/features/two_factor/**'
    - 'src/http/sign_in.rs'
    - 'src/http/password_confirmation.rs'
    - 'src/http/handlers/two_factor_challenges.rs'
    - 'src/http/handlers/password_confirmations.rs'
    - 'src/http/handlers/settings/two_factor.rs'
    - 'src/http/handlers/settings/recovery_codes.rs'
    - 'src/http/handlers/api/v1/two_factor_challenges.rs'
    - 'tests/two_factor/**'
    - 'tests/two_factor_concurrency.rs'
---

# Two-factor

The second step of signing in, for users who turn it on. Code in `src/features/two_factor/`, tests in `tests/two_factor/`. This is security code: change it only with a test that fails first.

## Vocabulary

- **Authenticator**: an `Authenticator`, a user's app and the secret it shares with us. It is **waiting** until its owner enters a right code, then **on**.
- **Code**: the six digits the app shows, new every thirty seconds (RFC 6238, `totp.rs`).
- **Recovery code**: one of eight that sign in once each, for a lost phone.
- **Challenge**: the question after the right password. The site keeps it in the session (`PendingSignIn`), the API in the cache (`ApiLoginChallenge`); both last five minutes.

## Rules

| Rule | Where |
| --- | --- |
| The session gets a new id when the password is accepted, so a cookie planted before it holds no challenge | `sign_in` (`src/http/sign_in.rs`) |
| A right password, or a reset link, never signs in an account with two-factor on | `sign_in` (`src/http/sign_in.rs`), `LoginApiUserAction`. A new way in ends at one of them, never at `Auth::login`, unless it is two factors itself, as a passkey is (`passkeys.md`) |
| Two-factor is on only after its owner entered a right code | `ConfirmTwoFactorAction` (`CodeIsWrong`, `NotStarted`) |
| A setup is shown and finished only in the browser that started it, or whoever knows the password could leave one, with a key they kept, for the owner to finish | the session holds its id (`settings/two_factor.rs`); `ConfirmTwoFactorAction` answers `NotStarted` for another |
| A code works once, and so does every older one | `Authenticator::last_step` |
| A recovery code works once (`RecoveryCodeIsWrong`), even sent twice at the same moment | `PassTwoFactorChallengeAction`, which locks the authenticator (`tests/two_factor_concurrency.rs`) |
| A challenge ends when the password changes, so whoever knew the old one cannot finish with it | `ProvenPassword`, checked under a lock by `PassTwoFactorChallengeAction` |
| An account's codes may be tried five times a minute, from the site and the API together, however often the password is proven | `PassTwoFactorChallengeAction` counts, so no caller can forget to |
| Recovery codes, too long to guess, are limited only by address, so nobody can use up the owner's tries | the `login` and `api-login` throttles on the routes |
| An account's codes may be tried fifty times a day, right ones included; after that only a recovery code or a passkey gets in (`TooManyCodes`). A password reset gives them back | `PassTwoFactorChallengeAction`; `RestoreCodeTriesAction`, from the listeners of `PasswordNoLongerEnough` |
| Turning it on ends what the password alone had let in: other browsers, API tokens, connected apps, and passkeys, which the password alone could add. All of it or nothing | `ConfirmTwoFactorAction`: the listeners of `PasswordNoLongerEnough`, then the same password set again, which signs the others out |
| An API challenge is completed once | `CompleteApiLoginAction` |
| Setting up again never replaces an authenticator that is on (`AlreadyOn`) | `StartTwoFactorAction` |
| Every page that changes how the account signs in asks for the password again, for three hours | `require_password_confirmation` on the route |
| The secret and the recovery codes are encrypted with `APP_KEY` | `Encrypted` columns |
| Recovery codes are shown once, when they are made, and only while two-factor is on (`NotOn`) | the `newRecoveryCodes` flash, `RegenerateRecoveryCodesAction` |

A user who loses both the phone and the recovery codes is locked out: someone with database access deletes their `authenticators` row, after checking who is asking. Losing `APP_KEY` makes every secret unreadable, so keep the old key in `APP_PREVIOUS_KEYS`.

## Actions

`StartTwoFactorAction`, `ConfirmTwoFactorAction`, `RegenerateRecoveryCodesAction`, `TurnOffTwoFactorAction`, `PassTwoFactorChallengeAction`, `RestoreCodeTriesAction`.

## Queries

`AuthenticatorQuery` (the user's, on or waiting).
