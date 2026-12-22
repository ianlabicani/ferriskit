import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { extname, join, resolve } from 'node:path';
import { after, before, test } from 'node:test';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { build } from 'vite';
import { accessibilityProblems } from './accessibility.mjs';
import { openPage } from './support.mjs';

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' };
const out = mkdtempSync(join(tmpdir(), 'ferriskit-fixture-'));
let server;
let url;

before(async () => {
    await build({
        configFile: false,
        logLevel: 'error',
        root: resolve('tests/browser/fixtures'),
        plugins: [react(), tailwindcss()],
        resolve: { alias: { '@': resolve('resources/js') } },
        build: {
            outDir: out,
            emptyOutDir: true,
            rollupOptions: { input: resolve('tests/browser/fixtures/file-dropzone.html') },
        },
    });
    server = createServer((request, response) => {
        try {
            const body = readFileSync(join(out, new URL(request.url, 'http://localhost').pathname));
            response
                .writeHead(200, { 'content-type': TYPES[extname(request.url)] ?? 'application/octet-stream' })
                .end(body);
        } catch {
            response.writeHead(404).end();
        }
    });
    await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
    url = `http://127.0.0.1:${server.address().port}/file-dropzone.html`;
});

after(() => {
    server?.close();
    rmSync(out, { recursive: true, force: true });
});

async function open() {
    const page = await openPage({ width: 375, height: 812 });
    await page.goto(url);
    await page.until(() => document.querySelector('#photo'));
    return page;
}

/** Drops or pastes files, as a person's browser would, and says whether the page took the event. */
function give(page, how, target, files) {
    return page.run(
        (how, target, files) => {
            const transfer = new DataTransfer();
            for (const [name, type, bytes] of files) {
                transfer.items.add(new File([new Uint8Array(bytes)], name, { type }));
            }
            const options = { bubbles: true, cancelable: true };
            const event =
                how === 'paste'
                    ? new ClipboardEvent('paste', { clipboardData: transfer, ...options })
                    : new DragEvent(how, { dataTransfer: transfer, ...options });
            document.querySelector(target).dispatchEvent(event);
            return event.defaultPrevented;
        },
        how,
        target,
        files,
    );
}

/** The names of the files each field would submit. */
function submitted(page) {
    return page.run(() => [...new FormData(document.querySelector('form'))].map(([field, file]) => [field, file.name]));
}

void test('dropped files add up, and go with the form', async () => {
    const page = await open();
    assert.deepEqual(await submitted(page), []);

    await give(page, 'drop', '#documents', [['a.txt', 'text/plain', 3]]);
    await page.see('a.txt');
    await give(page, 'drop', '#documents', [['b.txt', 'text/plain', 4]]);
    await page.see('b.txt');

    assert.deepEqual(await submitted(page), [
        ['documents[]', 'a.txt'],
        ['documents[]', 'b.txt'],
    ]);
    page.assertNoProblems();
});

void test('a pasted file can be removed, which returns the focus', async () => {
    const page = await open();
    await give(page, 'paste', '#photo', [['shot.png', 'image/png', 10]]);
    await page.see('shot.png');

    await page.click('Remove shot.png');
    await page.until(() => !document.body.innerText.includes('shot.png') && document.activeElement.id === 'photo');
    assert.deepEqual(await submitted(page), []);
});

void test('a file of the wrong type or size is refused with a reason, and the good one stays', async () => {
    const page = await open();
    await give(page, 'drop', '#photo', [['good.png', 'image/png', 10]]);
    await page.see('good.png');

    await give(page, 'drop', '#photo', [['notes.txt', 'text/plain', 10]]);
    await page.see('notes.txt was not added. Choose a PNG file.');
    await give(page, 'drop', '#photo', [['big.png', 'image/png', 2048]]);
    await page.see('big.png was not added. It is 2 KB, and the limit is 1 KB.');

    assert.deepEqual(await submitted(page), [['photo', 'good.png']]);
});

void test('it says where a file will land, and ignores one that misses', async () => {
    const page = await open();
    await give(page, 'dragover', '#photo', [['a.png', 'image/png', 10]]);
    await page.see('Drop to add');

    assert.equal(await give(page, 'drop', 'h1', [['a.png', 'image/png', 10]]), true);
    assert.deepEqual(await submitted(page), []);
});

void test('it is accessible with a file and a refusal showing', async () => {
    const page = await open();
    await give(page, 'drop', '#photo', [
        ['good.png', 'image/png', 10],
        ['notes.txt', 'text/plain', 10],
    ]);
    await page.see('notes.txt was not added');

    assert.deepEqual(await accessibilityProblems(page), []);
});
