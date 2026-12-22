import assert from 'node:assert/strict';
import { test } from 'node:test';
import { acceptsFile, describeAccept, formatBytes } from './files.ts';

const pdf = new File(['x'], 'Report.PDF', { type: 'application/pdf' });

await test('sizes read in bytes, KB, and MB', () => {
    assert.equal(formatBytes(512), '512 bytes');
    assert.equal(formatBytes(1536), '1.5 KB');
    assert.equal(formatBytes(2 * 1024 * 1024), '2 MB');
});

await test('a file matches an accept list by extension, type, or group', () => {
    assert.equal(acceptsFile(pdf, '.pdf'), true);
    assert.equal(acceptsFile(pdf, 'application/pdf'), true);
    assert.equal(acceptsFile(pdf, 'image/*'), false);
    assert.equal(acceptsFile(pdf, undefined), true);
});

await test('an accept list reads as words', () => {
    assert.equal(describeAccept('image/png,.pdf'), 'PNG or PDF');
    assert.equal(describeAccept('image/*'), 'any image');
});
