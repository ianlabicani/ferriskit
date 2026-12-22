import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ServerRefusal, explainPasskeyError } from './passkeys.ts';

const named = (name: string) => Object.assign(new Error('from the browser'), { name });

await test('closing the browser’s own dialog is not an error', () => {
    assert.equal(explainPasskeyError(named('NotAllowedError')), null);
    assert.equal(explainPasskeyError(named('AbortError')), null);
});

await test('each refusal says what to do', () => {
    assert.match(explainPasskeyError(named('InvalidStateError')) ?? '', /already has a passkey/);
    assert.match(explainPasskeyError(new ServerRefusal(429)) ?? '', /Wait a minute/);
    assert.match(explainPasskeyError(new ServerRefusal(423)) ?? '', /confirm your password/);
    assert.match(explainPasskeyError(new ServerRefusal(422)) ?? '', /Remove one/);
    assert.match(explainPasskeyError(new TypeError('Failed to fetch')) ?? '', /try again/);
    assert.match(explainPasskeyError('odd') ?? '', /try again/);
});
