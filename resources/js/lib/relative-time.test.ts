import assert from 'node:assert/strict';
import { test } from 'node:test';

import { relativeTime } from './relative-time.ts';

const now = new Date('2026-12-09T12:00:00Z');
const format = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });

await test('it picks the largest unit that fits', () => {
    assert.equal(relativeTime('2026-12-06T12:00:00Z', now), format.format(-3, 'day'));
    assert.equal(relativeTime('2026-12-09T09:00:00Z', now), format.format(-3, 'hour'));
    assert.equal(relativeTime('2027-02-09T12:00:00Z', now), format.format(2, 'month'));
});

await test('it reads RFC 3339 timestamps the way the server sends them', () => {
    assert.equal(relativeTime('2026-12-09T11:59:30Z', now), format.format(-30, 'second'));
});
