import assert from 'node:assert/strict';
import { test } from 'node:test';

import { initials } from './initials.ts';

await test('it takes the first and last names', () => {
    assert.equal(initials('Ada Lovelace'), 'AL');
    assert.equal(initials('Grace Brewster Murray Hopper'), 'GH');
});

await test('it handles one name, extra spaces, and no name', () => {
    assert.equal(initials('ada'), 'A');
    assert.equal(initials('  Regional   Admin  '), 'RA');
    assert.equal(initials(''), '');
});

await test('it keeps a letter outside the basic plane whole', () => {
    assert.equal(initials('𝒜da Lovelace'), '𝒜L');
});
