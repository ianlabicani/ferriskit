import assert from 'node:assert/strict';
import { test } from 'node:test';

import { route, url } from './route.ts';

await test('it fills required, optional, and wildcard parameters', () => {
    assert.equal(url('/roles/{role}', { role: 7 }), '/roles/7');
    assert.equal(url('/archive/{year?}/{month?}', { year: 2026 }), '/archive/2026');
    assert.equal(url('/archive/{year?}', {}), '/archive');
    assert.equal(url('/files/{*path}', { path: 'a b/c' }), '/files/a%20b/c');
});

await test('it encodes parameters and skips empty query values', () => {
    assert.equal(url('/users/{user}', { user: 'a/b' }), '/users/a%2Fb');
    assert.equal(
        url('/roles', {}, { query: { search: 'ad min', page: 2, empty: '', none: null } }),
        '/roles?search=ad+min&page=2',
    );
});

await test('it refuses a missing required parameter', () => {
    assert.throws(() => url('/roles/{role}', {}), /Missing route parameter "role"/);
});

await test('it pairs the url with its method for Inertia', () => {
    assert.deepEqual(route('patch', '/roles/7'), { method: 'patch', url: '/roles/7' });
});
