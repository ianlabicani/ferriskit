// Drives an installed Chrome over its DevTools protocol, with nothing to install: Node has the
// WebSocket. Starts the app on its own database and port. See `.ai/rules/tests.md`.

import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { hash } from 'node:crypto';
import { existsSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';

// In a worktree `.git` is a file. Each has a port and a database of its own, so they can run at once.
const WORKTREE = statSync('.git').isFile() ? parseInt(hash('sha1', process.cwd()).slice(0, 6), 16) % 1000 : null;
const PORT = Number(process.env.BROWSER_PORT ?? (WORKTREE === null ? 8002 : 8200 + WORKTREE));
export const DATABASE =
    process.env.BROWSER_DATABASE_URL ??
    `postgres://postgres@127.0.0.1/ferriskit_browser${WORKTREE === null ? '' : `_${WORKTREE}`}`;
export const URL_BASE = `http://localhost:${PORT}`;
const TIMEOUT = 10_000;
/** A CI machine that has never run Chrome can take longer than a page may. */
const CHROME_TIMEOUT = 60_000;
const CHROMES = [
    process.env.CHROME_PATH,
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
];
const APP_ENV = {
    ...process.env,
    APP_ENV: 'local',
    APP_URL: URL_BASE,
    // Every table in it is dropped at the start of each run.
    DATABASE_URL: DATABASE,
    MAIL_MAILER: 'mailbox',
    QUEUE_CONNECTION: 'sync',
    SUPER_ADMIN_EMAIL: 'admin@example.com',
    SUPER_ADMIN_PASSWORD: 'password',
};

let server;
let chrome;
let profile;
let socket;
let lastId = 0;
const replies = new Map();
const pages = new Map();

function laravel(...args) {
    const run = spawnSync('cargo', ['run', '-q', '--', ...args], { env: APP_ENV, encoding: 'utf8' });
    assert.equal(run.status, 0, `${args.join(' ')} failed:\n${run.stdout}${run.stderr}`);
}

async function until(what, check, timeout = TIMEOUT) {
    const deadline = Date.now() + timeout;
    for (;;) {
        const value = await check();
        if (value) {
            return value;
        }
        assert.ok(Date.now() < deadline, `timed out waiting for ${what}`);
        await sleep(25);
    }
}

function send(method, params = {}, sessionId) {
    const id = ++lastId;
    socket.send(JSON.stringify({ id, method, params, sessionId }));
    return new Promise((resolve, reject) => replies.set(id, { resolve, reject, method }));
}

function receive({ data }) {
    const message = JSON.parse(data);
    if (message.id === undefined) {
        pages.get(message.sessionId)?.on(message.method, message.params);
        return;
    }
    const { resolve, reject, method } = replies.get(message.id);
    replies.delete(message.id);
    if (message.error) {
        reject(new Error(`${method}: ${message.error.message}`));
    } else {
        resolve(message.result);
    }
}

before(
    async () => {
        const binary = CHROMES.find((path) => path && existsSync(path));
        assert.ok(binary, 'no Chrome found; set CHROME_PATH');
        assert.ok(!(await fetch(URL_BASE).catch(() => null)), `something already answers on port ${PORT}; stop it`);

        laravel('migrate:fresh', '--seed', '--force');
        server = spawn('cargo', ['run', '-q', '--', 'serve', '--port', String(PORT)], {
            env: APP_ENV,
            stdio: 'ignore',
        });
        await until('the app', () =>
            fetch(`${URL_BASE}/up`).then(
                (up) => up.ok,
                () => false,
            ),
        );

        profile = mkdtempSync(join(tmpdir(), 'ferriskit-browser-'));
        chrome = spawn(
            binary,
            [
                '--headless=new',
                '--no-first-run',
                // Chrome draws no frames for a tab it thinks nobody sees, and a closing dialog waits for one.
                '--disable-backgrounding-occluded-windows',
                '--disable-renderer-backgrounding',
                '--remote-debugging-port=0',
                `--user-data-dir=${profile}`,
                'about:blank',
            ],
            { stdio: ['ignore', 'ignore', 'pipe'] },
        );
        let log = '';
        chrome.stderr.on('data', (chunk) => (log += chunk));
        const address = await until(
            'Chrome',
            () => log.match(/DevTools listening on (ws:\S+)/)?.[1],
            CHROME_TIMEOUT,
        ).catch((error) => {
            throw new Error(`Chrome did not start. It said:\n${log}`, { cause: error });
        });
        socket = new WebSocket(address);
        socket.addEventListener('message', receive);
        await new Promise((resolve, reject) => {
            socket.addEventListener('open', resolve, { once: true });
            socket.addEventListener('error', reject, { once: true });
        });
    },
    { timeout: 300_000 },
);

after(async () => {
    server?.kill('SIGTERM');
    if (chrome) {
        const gone = new Promise((resolve) => chrome.once('exit', resolve));
        chrome.kill();
        await gone;
        // Chrome may have started its updater, which outlives it, holds this pipe, and would keep Node waiting.
        chrome.stderr.destroy();
        rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    }
    socket?.close();
});

/** One tab with cookies of its own. */
class Page {
    problems = [];
    /** What `window.confirm` asked, and what to answer. */
    asked = 0;
    answer = true;

    constructor(session) {
        this.session = session;
    }

    on(method, params) {
        if (method === 'Runtime.exceptionThrown') {
            this.problems.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
        } else if (method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(params.type)) {
            this.problems.push(params.args.map((arg) => arg.value ?? arg.description).join(' '));
        } else if (method === 'Log.entryAdded' && params.entry.level === 'error') {
            this.problems.push(`${params.entry.text} ${params.entry.url ?? ''}`);
        } else if (method === 'Network.requestWillBeSent') {
            const { protocol, hostname } = new URL(params.request.url);
            if (protocol.startsWith('http') && !['localhost', '127.0.0.1'].includes(hostname)) {
                this.problems.push(`the page depends on another site: ${params.request.url}`);
            }
        } else if (method === 'Page.javascriptDialogOpening') {
            const leaving = params.type === 'beforeunload';
            this.asked += leaving ? 0 : 1;
            void this.send('Page.handleJavaScriptDialog', { accept: leaving || this.answer });
        }
    }

    send(method, params) {
        return send(method, params, this.session);
    }

    /** Runs a function in the page and returns its JSON result; an element comes back as `true`. */
    async run(fn, ...args) {
        const expression = `Promise.resolve((${fn})(...${JSON.stringify(args)})).then((it) => it instanceof Node || it)`;
        const { result, exceptionDetails } = await this.send('Runtime.evaluate', {
            expression,
            awaitPromise: true,
            returnByValue: true,
            userGesture: true,
        });
        assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
        return result.value;
    }

    /** Waits until a function in the page returns something truthy, and returns it. */
    until(fn, ...args) {
        // A navigation in progress has no page to ask.
        return until(`${fn} ${args.join(' ')}`, () => this.run(fn, ...args).catch(() => null));
    }

    async goto(url) {
        const wanted = url.startsWith('/') ? URL_BASE + url : url;
        const { errorText } = await this.send('Page.navigate', { url: wanted });
        assert.ok(!errorText, `${wanted}: ${errorText}`);
        await this.until((wanted) => location.href === wanted && document.readyState === 'complete', wanted).catch(
            async (error) => {
                const state = await this.run(() => [
                    location.href,
                    document.readyState,
                    performance
                        .getEntriesByType('resource')
                        .map((r) => `${r.name} ${r.responseStatus} ${r.responseEnd}`),
                ]).catch(String);
                throw new Error(`${error.message}\n${JSON.stringify(state, null, 1)}\n${this.problems.join('\n')}`);
            },
        );
    }

    see(text) {
        return this.until((text) => document.body.innerText.includes(text), text);
    }

    gone(selector) {
        return this.until((selector) => !document.querySelector(selector), selector);
    }

    at(path) {
        return this.until((path) => location.pathname === path, path);
    }

    /** Clicks, with the mouse, the enabled button or link of this exact name. */
    async click(name) {
        const point = await this.until(async (name) => {
            const scope = document.querySelector('[role=dialog]') ?? document;
            const found = [...scope.querySelectorAll('button, a')].find(
                (each) => (each.getAttribute('aria-label') ?? each.textContent).trim() === name && !each.disabled,
            );
            found?.scrollIntoView({ block: 'center' });
            const before = found?.getBoundingClientRect();
            // A font or an image that arrives now would move it from under the mouse.
            await new Promise((later) => setTimeout(later, 50));
            const box = found?.getBoundingClientRect();
            return box?.width && box.x === before.x && box.y === before.y
                ? { x: box.x + box.width / 2, y: box.y + box.height / 2 }
                : null;
        }, name);
        for (const type of ['mousePressed', 'mouseReleased']) {
            await this.send('Input.dispatchMouseEvent', { type, ...point, button: 'left', clickCount: 1 });
        }
    }

    /** Replaces a field's text, as if typed. */
    async fill(selector, text) {
        await this.until((selector) => {
            const field = document.querySelector(selector);
            field?.focus();
            field?.select();
            return document.activeElement === field && field !== null;
        }, selector);
        await this.send('Input.insertText', { text });
    }

    async press(key) {
        const codes = { Escape: 27, Tab: 9, Enter: 13 };
        const event = { key, code: key, windowsVirtualKeyCode: codes[key], text: key === 'Enter' ? '\r' : undefined };
        await this.send('Input.dispatchKeyEvent', { type: 'keyDown', ...event });
        await this.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event });
    }

    async login(email = 'admin@example.com', password = 'password') {
        await this.goto('/login');
        await this.fill('#email', email);
        await this.fill('#password', password);
        await this.click('Log in');
    }

    assertNoProblems() {
        assert.deepEqual(this.problems, []);
    }
}

export async function openPage({ width = 1280, height = 900, theme = 'light' } = {}) {
    const { browserContextId } = await send('Target.createBrowserContext');
    const { targetId } = await send('Target.createTarget', { url: 'about:blank', browserContextId, newWindow: true });
    const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
    const page = new Page(sessionId);
    pages.set(sessionId, page);
    for (const domain of ['Page', 'Runtime', 'Log', 'Network']) {
        await page.send(`${domain}.enable`);
    }
    await page.send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await page.send('Page.bringToFront');
    await page.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 768 });
    await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: theme }] });
    return page;
}
