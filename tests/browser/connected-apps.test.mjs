import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { after, before, test } from 'node:test';
import { authorizeUrl, callTool, exchange, register } from './oauth.mjs';
import { openPage } from './support.mjs';

/** The assistant's own page, on this computer, where its answer arrives. */
let assistant;
let callback;

before(async () => {
    assistant = createServer((_, response) => {
        response
            .writeHead(200, { 'content-type': 'text/html' })
            .end('<link rel="icon" href="data:,">Back in the assistant');
    });
    await new Promise((ready) => assistant.listen(0, '127.0.0.1', ready));
    callback = `http://127.0.0.1:${assistant.address().port}/callback`;
});

after(() => assistant?.close());

/** Opens the assistant's request signed out, and signs in on the way. */
async function ask(client) {
    const page = await openPage();
    await page.goto('/login');
    await page.run((url) => void (location.href = url), authorizeUrl(client));
    await page.until(() => location.pathname === '/login' && document.querySelector('#email'));
    await page.fill('#email', 'test@example.com');
    await page.fill('#password', 'password');
    await page.click('Log in');
    await page.at('/confirm-password');
    await page.fill('#password', 'password');
    await page.click('Confirm');
    await page.see('Connect Test assistant?');
    await page.see('a program on this computer');
    return page;
}

/** What the assistant was told, once the browser is back on its page. */
async function outcome(page) {
    await page.see('Back in the assistant');
    return page.run(() => Object.fromEntries(new URLSearchParams(location.search)));
}

void test('an assistant connects, acts as the user, and stops when disconnected', async () => {
    const client = await register(callback);
    const page = await ask(client);

    await page.click('Approve');
    const { code, state } = await outcome(page);
    assert.equal(state, 'state 1');
    // Inertia is told to leave the page with a 409, which the browser reports.
    page.problems = page.problems.filter((problem) => !problem.includes('409'));
    const { access_token: accessToken } = await (await exchange(client, code)).json();
    const answer = await (await callTool(accessToken, 'show_my_profile')).json();
    assert.equal(answer.result.structuredContent.email, 'test@example.com');

    await page.goto('/settings/ai-assistants');
    await page.click('Disconnect Test assistant');
    await page.until(() => document.querySelector('[role=dialog]'));
    await page.click('Disconnect');
    await page.see('You haven’t connected any apps.');
    assert.equal((await callTool(accessToken, 'show_my_profile')).status, 401);
    page.assertNoProblems();
});

void test('denying sends the assistant away with nothing', async () => {
    const page = await ask(await register(callback));

    await page.click('Deny');
    const { error, code } = await outcome(page);
    assert.deepEqual([error, code], ['access_denied', undefined]);
});
