import assert from 'node:assert/strict';
import { test } from 'node:test';
import { giveDevice } from './passkey-device.mjs';
import { openPage } from './support.mjs';
import { openConfirmed } from './two-factor.mjs';

const EMAIL = 'test@example.com';

async function logOut(page) {
    await page.send('Network.clearBrowserCookies');
    await page.goto('/login');
}

void test('a passkey is added, signs in, confirms who is there, and stops when removed', async () => {
    const page = await openPage();
    await giveDevice(page);
    await page.login(EMAIL);
    await page.at('/dashboard');
    await openConfirmed(page, '/settings/passkeys');
    await page.see('You haven’t added any passkeys.');

    await page.fill('#name', 'My laptop');
    await page.click('Add passkey');
    await page.see('My laptop');
    await page.see('never used');
    await page.fill('#name', 'Again');
    await page.click('Add passkey');
    await page.see('already has a passkey');

    await logOut(page);
    await page.click('Log in with a passkey');
    await page.at('/dashboard');

    await page.run(() => void (location.href = '/settings/passkeys'));
    await page.at('/confirm-password');
    await page.click('Use a passkey instead');
    await page.at('/settings/passkeys');
    await page.see('last used');

    await page.click('Remove My laptop');
    await page.until(() => document.querySelector('[role=dialog]'));
    await page.click('Remove');
    await page.see('You haven’t added any passkeys.');
    await logOut(page);
    await page.click('Log in with a passkey');
    await page.see('This passkey is not registered here.');
    assert.equal(await page.run(() => location.pathname), '/login');
    page.assertNoProblems();
});
