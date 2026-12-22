import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openPage } from './support.mjs';
import { openConfirmed } from './two-factor.mjs';

const DIALOG = '[role=dialog]';
const NAME = `${DIALOG} #name`;

async function roles() {
    const page = await openPage();
    await page.login();
    await page.at('/dashboard');
    await page.goto('/settings/roles');
    return page;
}

void test('a failed login describes its error and focuses the email', async () => {
    const page = await openPage();
    await page.login('admin@example.com', 'wrong-password');

    await page.see('These credentials do not match our records.');
    await page.until(() => document.activeElement.id === 'email');
    const described = await page.run(() => {
        const email = document.querySelector('#email');
        const errors = email
            .getAttribute('aria-describedby')
            .split(' ')
            .map((id) => document.getElementById(id));
        return email.getAttribute('aria-invalid') === 'true' && errors.some((error) => error?.innerText);
    });
    assert.ok(described);
});

void test('a role is created from the dialog, and a taken name keeps it open', async () => {
    const page = await roles();

    await page.click('Create role');
    await page.until((name) => document.activeElement === document.querySelector(name), NAME);
    await page.fill(NAME, 'editor');
    await page.click('Save');
    await page.gone(DIALOG);
    await page.see('editor');

    await page.click('Create role');
    await page.fill(NAME, 'editor');
    await page.click('Save');
    await page.see('has already been taken');
    await page.until((name) => document.activeElement === document.querySelector(`${name}[aria-invalid=true]`), NAME);
    assert.equal(page.asked, 0);
});

void test('Escape asks before it discards what was typed in a dialog', async () => {
    const page = await roles();

    await page.click('Create role');
    await page.press('Escape');
    await page.gone(DIALOG);
    assert.equal(page.asked, 0);

    await page.click('Create role');
    await page.fill(NAME, 'author');
    await page.until(() => !document.querySelector('[role=dialog] [type=submit]').disabled);
    page.answer = false;
    await page.press('Escape');
    await until(() => page.asked === 1);
    assert.equal(await page.run((name) => document.querySelector(name).value, NAME), 'author');

    page.answer = true;
    await page.press('Escape');
    await page.gone(DIALOG);
    assert.equal(page.asked, 2);
});

void test('Escape right after the first change asks too', async () => {
    const page = await roles();
    await page.click('Create role');
    await page.until((name) => document.activeElement === document.querySelector(name), NAME);

    page.answer = false;
    // Pressed in the first task after React shows the change, before anything is painted.
    await page.run((name) => {
        const field = document.querySelector(name);
        return new Promise((resolve) => {
            new MutationObserver((_, observer) => {
                observer.disconnect();
                field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
                resolve(true);
            }).observe(field.form.querySelector('[type=submit]'), { attributeFilter: ['disabled'] });
            Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(field, 'e');
            field.dispatchEvent(new Event('input', { bubbles: true }));
        });
    }, NAME);

    await until(() => page.asked === 1);
    assert.equal(await page.run((name) => document.querySelector(name).value, NAME), 'e');
});

void test('a link asks before it leaves a changed page, until the changes are saved', async () => {
    const page = await openPage();
    await page.login('test@example.com');
    await page.at('/dashboard');
    await page.goto('/settings/profile');
    await page.fill('#name', 'Ada Lovelace');
    await page.until(
        () => ![...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Save').disabled,
    );

    page.answer = false;
    await page.click('Password');
    await until(() => page.asked === 1);
    await page.at('/settings/profile');

    await page.click('Save');
    await page.see('Profile saved.');
    await page.click('Password');
    await page.at('/settings/password');
    assert.equal(page.asked, 1);
});

void test('a new email asks for the password, and saving it leaves nothing unsaved', async () => {
    const page = await openPage();
    // An account of its own, because the other tests sign in with the seeded one's email.
    await page.goto('/register');
    await page.fill('#name', 'Ada');
    await page.fill('#email', 'ada@example.com');
    await page.fill('#password', 'password');
    await page.fill('#password_confirmation', 'password');
    await page.click('Create account');
    await page.at('/verify-email');
    await page.goto('/settings/profile');
    await page.fill('#name', 'Ada Byron');
    assert.equal(await page.run(() => document.querySelector('#password')), null);

    await page.fill('#email', 'ada.byron@example.com');
    await page.until(() => document.querySelector('#password'));
    await page.fill('#password', 'wrong-password');
    await page.click('Save');
    await page.see('The password is incorrect.');

    await page.fill('#password', 'password');
    await page.click('Save');
    await page.see('Profile saved.');
    await page.gone('#password');
    await page.click('Password');
    await page.at('/verify-email');
    assert.equal(page.asked, 0);
});

void test('an API token is shown once, works, and stops when revoked', async () => {
    const page = await openPage();
    await page.login();
    await page.at('/dashboard');
    await openConfirmed(page, '/settings/api-tokens');

    await page.click('Create token');
    await page.fill(NAME, 'Script');
    await page.click('Save');
    await page.gone(DIALOG);
    const token = await page.until(() => document.querySelector('[role=status] code')?.textContent);
    const use = () =>
        page.run(
            (token) =>
                fetch('/api/v1/user', { credentials: 'omit', headers: { Authorization: `Bearer ${token}` } }).then(
                    (response) => response.status,
                ),
            token,
        );
    assert.equal(await use(), 200);

    await page.click('Revoke Script');
    await page.until(() => document.querySelector('[role=dialog]'));
    await page.click('Revoke');
    await page.see('No API tokens yet.');
    await page.gone('[role=status] code');
    assert.equal(await use(), 401);
});

async function until(check) {
    const deadline = Date.now() + 5000;
    while (!check()) {
        assert.ok(Date.now() < deadline, `timed out waiting for ${check}`);
        await new Promise((resolve) => setTimeout(resolve, 25));
    }
}
