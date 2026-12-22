// The authenticator app a user would hold, and the way to the page that sets it up.

import { createHmac } from 'node:crypto';

const BASE32 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

/** What the app shows `seconds` from now (RFC 6238). */
export function codeIn(secret, seconds = 0) {
    const bits = [...secret].map((c) => BASE32.indexOf(c).toString(2).padStart(5, '0')).join('');
    const key = Buffer.from(bits.match(/.{8}/g).map((byte) => parseInt(byte, 2)));
    const step = Buffer.alloc(8);
    step.writeBigUInt64BE(BigInt(Math.floor((Date.now() / 1000 + seconds) / 30)));
    const hash = createHmac('sha1', key).update(step).digest();
    const start = hash.at(-1) & 0x0f;
    return String((hash.readUInt32BE(start) & 0x7fffffff) % 1_000_000).padStart(6, '0');
}

/** Opens a page that asks for the password again first. */
export async function openConfirmed(page, url, password = 'password') {
    await page.run((url) => void (location.href = url), url);
    await page.at('/confirm-password');
    await page.fill('#password', password);
    await page.click('Confirm');
    await page.at(url);
}

/** Starts the setup, unless it was started already, and returns the key shown for typing. */
export async function startSetup(page) {
    await openConfirmed(page, '/settings/two-factor');
    const waiting = await page
        .until(() => document.querySelector('h1, h2, h3') && document.body.innerText)
        .then((text) => text.includes('Scan this'));
    if (!waiting) {
        await page.click('Set up two-factor');
    }
    await page.see('Scan this');
    return page.run(() => document.querySelector('main code').innerText.trim());
}

/** Finishes the setup and returns the key. */
export async function turnOn(page) {
    const secret = await startSetup(page);
    await page.fill('#code', codeIn(secret));
    await page.fill('#password', 'password');
    await page.click('Turn on two-factor');
    await page.see('Save these recovery codes now');
    return secret;
}

export async function turnOff(page) {
    await page.click('Turn off two-factor');
    await page.until(() => document.querySelector('[role=dialog]'));
    await page.click('Turn off');
    await page.see('Set up two-factor');
}
