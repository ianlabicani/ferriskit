---
paths:
    - 'src/features/passkeys/**'
    - 'src/http/handlers/{passkey_sessions,passkey_confirmations,passkey_endpoints}.rs'
    - 'src/http/handlers/settings/passkeys.rs'
    - 'src/http/passkey_session.rs'
    - 'resources/js/lib/passkeys.ts'
    - 'tests/passkeys/**'
    - 'tests/passkeys_concurrency.rs'
---

# Passkeys

Signing in with a device instead of a password (WebAuthn). Code in `src/features/passkeys/`, tests in `tests/passkeys/`. `webauthn-rs` checks every signature; never check one by hand. This is security code: change it only with a test that fails first.

## Vocabulary

- **Passkey**: a `Passkey`, the public half of a key a user's device or password manager holds.
- **Device**: whatever holds the private half. It checks its owner's fingerprint, face, or PIN before answering.
- **Ceremony**: one question to a device and its one answer, to make a passkey (**registration**) or to prove one (**sign-in**).
- **Relying party**: this site as devices know it, the host of `app_url`.

## Rules

| Rule | Where |
| --- | --- |
| A ceremony has one answer, right or wrong, within five minutes (`CeremonyEnded`) | `end` (`ceremony.rs`); its state stays in the cache, never in the browser |
| A registration is finished by the user who began it | the user's id in the ceremony's key |
| An answer given to sign in does not confirm who is there, nor one user's confirmation another's | `PasskeyPurpose`, in the ceremony's key |
| A device that did not check its owner is refused (`NotVerified`) | `webauthn-rs`, which both ceremonies tell to require it |
| A device whose use counter did not advance is a copy and is refused, even beside the real one | `VerifyPasskeyAction`, which locks the passkey (`tests/passkeys_concurrency.rs`) |
| A passkey signs in the user it was made for, and nobody once removed (`NotRegistered`) | `VerifyPasskeyAction` |
| A passkey is registered once in the whole app (`AlreadyRegistered`) | `RegisterPasskeyAction`, and the unique `credential_id` |
| An account holds at most 20 passkeys (`TooMany`) | `RegisterPasskeyAction`, under the user's lock; `StartPasskeyRegistrationAction` says so before the device makes one |
| Removing a passkey signs out every browser it signed in, except the one it is removed in | `end_without_passkey` (`src/http/passkey_session.rs`). A browser signed in with the password stays |
| A passkey is both factors, so no code is asked for after it | `passkey_sessions::store`, the one handler that calls `Auth::login` without `sign_in` |
| Adding and removing ask who is there first, with the password or a passkey of the same user | `require_password_confirmation`, `passkey_confirmations::store` |
| A password reset, and turning on two-factor, remove every passkey, because whoever knew the password may have added one | `delete_passkeys` in `src/listeners/mod.rs`. Changing a known password keeps them |
| Another user's passkey looks missing | `DeletePasskeyAction` |
| Starting and answering are limited to ten requests a minute | the `passkey` throttle on the routes |

Changing the app's host (`APP_URL`, or `APP_DOMAIN`) ends every passkey, because devices tie them to it. The cache must be one that every server shares.

## Actions

`StartPasskeyRegistrationAction`, `RegisterPasskeyAction`, `DeletePasskeyAction`, `DeleteAllPasskeysAction`, `StartPasskeySignInAction`, `VerifyPasskeyAction`.

## Queries

`PasskeyListQuery`, `PasskeyExistsQuery`.

## Tests

The Rust tests replay what Chrome answered (`tests/passkeys/recording.json`), because they have no device to sign with. `tests/browser/record-passkeys.mjs` makes the recording again; it says when and how. `tests/browser/passkeys.test.mjs` uses a virtual device in a real browser.
