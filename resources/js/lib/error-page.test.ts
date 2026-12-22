import assert from 'node:assert/strict';
import { test } from 'node:test';
import { errorPageContent } from './error-page.ts';

await test('a known status has its own words', () => {
    assert.equal(errorPageContent(404).title, 'Page not found');
    assert.equal(errorPageContent(404).canRetry, false);
});

await test('an unknown server error reads like a 500 and can be retried', () => {
    assert.deepEqual(errorPageContent(502), errorPageContent(500));
    assert.equal(errorPageContent(502).canRetry, true);
});

await test('an unknown client error is not retried', () => {
    assert.equal(errorPageContent(418).canRetry, false);
});
