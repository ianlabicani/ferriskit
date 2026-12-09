// Each fixture breaks one frontend rule from .ai/rules/js.md; lint must refuse it with that rule.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';

function diagnostics(fixture) {
    let output;
    try {
        output = execFileSync('npx', ['vp', 'lint', '--format=json', `resources/js/__lint_fixtures__/${fixture}`], {
            env: { ...process.env, LINT_FIXTURES: '1' },
            encoding: 'utf8',
        });
    } catch (error) {
        output = error.stdout;
    }

    return JSON.parse(output.slice(output.indexOf('{'))).diagnostics.map((diagnostic) => diagnostic.code);
}

await test('a raw form element outside components/ui is refused', () => {
    assert.deepEqual(diagnostics('raw-button.tsx'), ['react(forbid-elements)']);
});

await test('a page over 200 lines is refused', () => {
    assert.deepEqual(diagnostics('pages/long-page.tsx'), ['eslint(max-lines)']);
});
