import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openPage } from './support.mjs';
import { codeIn, startSetup, turnOff } from './two-factor.mjs';

const EMAIL = 'test@example.com';

void test('a user turns two-factor on, signs in with a code and a recovery code, and turns it off', async () => {
    const page = await openPage();
    await page.login(EMAIL);
    await page.at('/dashboard');
    const secret = await startSetup(page);
    // The picture is one the browser can draw.
    await page.until(() => document.querySelector('img[alt^="QR"]')?.naturalWidth > 0);

    await page.fill('#password', 'password');
    await page.fill('#code', '000000');
    await page.click('Turn on two-factor');
    await page.see('That code is wrong');
    await page.until(() => document.querySelector('#code').value === '');
    await page.fill('#code', codeIn(secret));
    await page.click('Turn on two-factor');
    await page.see('Save these recovery codes now');
    const codes = await page.run(() => [...document.querySelectorAll('main li')].map((item) => item.innerText));
    const recovery = codes.filter((code) => /^\w{10}-\w{10}$/.test(code));
    assert.equal(recovery.length, 8);
    page.assertNoProblems();

    const phone = await openPage();
    await phone.login(EMAIL);
    await phone.at('/two-factor-challenge');
    await phone.until(() => document.activeElement.id === 'code');
    // The code just used is spent, so the next one, which a slow clock may already show.
    await phone.fill('#code', codeIn(secret, 30));
    await phone.click('Log in');
    await phone.at('/dashboard');
    phone.assertNoProblems();

    const spare = await openPage();
    await spare.login(EMAIL);
    await spare.at('/two-factor-challenge');
    await spare.click('Use a recovery code');
    await spare.fill('#recovery_code', recovery[0]);
    await spare.click('Log in');
    await spare.at('/dashboard');
    spare.assertNoProblems();

    await page.goto('/settings/two-factor');
    await page.see('You have 7 recovery codes left');
    await turnOff(page);
    page.assertNoProblems();
});
