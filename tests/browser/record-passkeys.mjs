// Records what a real browser answers, and the state each answer is checked against, for the Rust
// tests, which have no device to sign with. Needs `psql`. The answers name the site they were made
// for, so it runs on the port the Rust tests' `APP_URL` has. Only after `webauthn-rs` changes its state:
//   npm run build && BROWSER_PORT=8000 node --test --test-isolation=none tests/browser/record-passkeys.mjs
//   npx vp fmt tests/passkeys/recording.json

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { test } from 'node:test';
import { giveDevice } from './passkey-device.mjs';
import { openPage } from './support.mjs';
import { openConfirmed } from './two-factor.mjs';

const DATABASE = process.env.BROWSER_DATABASE_URL ?? 'postgres://postgres@127.0.0.1/ferriskit_browser';

function stateOf(ceremony) {
    const sql = `select value from cache where key like '%passkey:%:${ceremony}'`;
    const { stdout, stderr } = spawnSync('psql', [DATABASE, '-At', '-c', sql], { encoding: 'utf8' });
    assert.ok(stdout, stderr);
    return JSON.parse(stdout);
}

/** One ceremony, with the device told to verify its owner or not. */
async function record(page, url, verification) {
    const { ceremony, options, answer } = await page.run(
        async (url, verification) => {
            const response = await fetch(url, { headers: { Accept: 'application/json' } });
            const { ceremony, options } = await response.json();
            const making = 'user' in options;
            const asked = making ? options : { ...options, userVerification: verification };
            const credential = making
                ? await navigator.credentials.create({
                      publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(asked),
                  })
                : await navigator.credentials.get({
                      publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(asked),
                  });
            return { ceremony, options, answer: credential.toJSON() };
        },
        url,
        verification,
    );
    return { options, recorded: { state: stateOf(ceremony), answer } };
}

void test('record', async () => {
    const page = await openPage();
    await giveDevice(page);
    await page.login('test@example.com');
    await page.at('/dashboard');
    await openConfirmed(page, '/settings/passkeys');
    const { options, recorded: registration } = await record(page, '/settings/passkeys/create', 'required');
    const user = Buffer.from(options.user.id, 'base64url').toString('hex');

    await page.send('Network.clearBrowserCookies');
    await page.goto('/login');
    const { recorded: first } = await record(page, '/passkeys/login', 'required');
    const { recorded: second } = await record(page, '/passkeys/login', 'required');
    const { recorded: unverified } = await record(page, '/passkeys/login', 'discouraged');

    const recording = { user, registration, first, second, unverified };
    writeFileSync('tests/passkeys/recording.json', `${JSON.stringify(recording, null, 4)}\n`);
});
