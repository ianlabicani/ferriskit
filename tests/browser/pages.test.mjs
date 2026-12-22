import assert from 'node:assert/strict';
import { globSync } from 'node:fs';
import { test } from 'node:test';
import { accessibilityProblems } from './accessibility.mjs';
import { authorizeUrl, register } from './oauth.mjs';
import { openPage } from './support.mjs';
import { openConfirmed, startSetup, turnOff, turnOn } from './two-factor.mjs';

const admin = (url) => async (page) => {
    await page.login();
    await page.at('/dashboard');
    return url;
};
const guest = (url) => () => url;

let registered = 0;
/** A user with two-factor on, stopped at the question. It is off again after, for the other tests. */
async function challenged(page) {
    const owner = await openPage();
    await owner.login('test@example.com');
    await owner.at('/dashboard');
    await turnOn(owner);
    await page.login('test@example.com');
    await page.at('/two-factor-challenge');
    await turnOff(owner);
    return '/two-factor-challenge';
}

/** Every page in resources/js/pages, and how to reach it. */
const PAGES = {
    Welcome: guest('/'),
    Error: guest('/no-such-page'),
    Dashboard: admin('/dashboard'),
    'Auth/Login': guest('/login'),
    'Auth/Register': guest('/register'),
    'Auth/ForgotPassword': guest('/forgot-password'),
    'Auth/ResetPassword': guest('/reset-password/token?email=ana%40example.com'),
    'Auth/ConfirmPassword': admin('/confirm-password'),
    'Auth/TwoFactorChallenge': challenged,
    'Auth/VerifyEmail': async (page) => {
        await page.goto('/register');
        await page.fill('#name', 'Ana');
        await page.fill('#email', `ana${++registered}@example.com`);
        await page.fill('#password', 'password');
        await page.fill('#password_confirmation', 'password');
        await page.click('Create account');
        await page.at('/verify-email');
        return '/verify-email';
    },
    'Dev/Mailbox/Index': guest('/dev/mailbox'),
    'Dev/Mailbox/Show': async (page) => {
        await page.goto('/forgot-password');
        await page.fill('#email', 'test@example.com');
        await page.press('Enter');
        await page.see('reset link');
        await page.goto('/dev/mailbox');
        return page.until(() => document.querySelector('a[href*="/dev/mailbox/"]')?.pathname);
    },
    'OAuth/Authorize': async (page) => {
        const client = await register('http://127.0.0.1:9/callback');
        await admin('')(page);
        await openConfirmed(page, '/settings/api-tokens');
        return authorizeUrl(client);
    },
    'Settings/AiAssistants': admin('/settings/ai-assistants'),
    'Settings/Profile': admin('/settings/profile'),
    'Settings/Passkeys': async (page) => {
        await admin('')(page);
        await openConfirmed(page, '/settings/passkeys');
        return '/settings/passkeys';
    },
    'Settings/Password': admin('/settings/password'),
    'Settings/ApiTokens/Index': async (page) => {
        await admin('')(page);
        await openConfirmed(page, '/settings/api-tokens');
        return '/settings/api-tokens';
    },
    'Settings/Permissions/Index': admin('/settings/permissions'),
    'Settings/Roles/Index': admin('/settings/roles'),
    'Settings/Roles/Permissions': async (page) => {
        await admin('')(page);
        await page.goto('/settings/roles');
        return page.until(() => document.querySelector('a[href$="/permissions"][href*="/roles/"]')?.pathname);
    },
    'Settings/TwoFactor': async (page) => {
        await admin('')(page);
        await startSetup(page);
        return '/settings/two-factor';
    },
    'Settings/Users/Index': admin('/settings/users'),
};

void test('every page is listed, so a new one is opened in a browser too', () => {
    const files = globSync('resources/js/pages/**/*.tsx')
        .filter((file) => !file.includes('/partials/'))
        .map((file) => file.slice('resources/js/pages/'.length, -'.tsx'.length));

    assert.deepEqual(Object.keys(PAGES).sort(), files.sort());
});

for (const theme of ['light', 'dark']) {
    for (const [component, reach] of Object.entries(PAGES)) {
        void test(`${component} opens on a phone in the ${theme} theme, with no error, sideways scroll, or accessibility problem`, async () => {
            const page = await openPage({ width: 375, height: 812, theme });
            const url = await reach(page);
            page.problems = [];
            await page.goto(url);

            const opened = await page.until(
                () => JSON.parse(document.querySelector('script[data-page]').textContent).component,
            );
            assert.equal(opened, component);
            await page.until(() => document.querySelector('#app')?.children.length > 0);
            const [content, screen, dark] = await page.run(() => [
                document.documentElement.scrollWidth,
                document.documentElement.clientWidth,
                document.documentElement.classList.contains('dark'),
            ]);
            assert.ok(content <= screen, `the page is ${content}px wide on a ${screen}px screen`);
            assert.equal(dark, theme === 'dark');
            // The browser itself reports the 404 the error page is served with.
            page.problems = page.problems.filter((problem) => component !== 'Error' || !problem.includes('404'));
            page.assertNoProblems();
            assert.deepEqual(await accessibilityProblems(page), []);
        });
    }
}

void test('keyboard users can jump past the navigation', async () => {
    const page = await openPage();
    await page.goto(await admin('/dashboard')(page));

    await page.press('Tab');
    await page.until(() => document.activeElement.getAttribute('href') === '#main-content');
    await page.press('Enter');
    await page.until(() => document.activeElement.id === 'main-content');
});
