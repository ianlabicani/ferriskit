import assert from 'node:assert/strict';
import { test } from 'node:test';
import { accessibilityProblems } from './accessibility.mjs';
import { openPage } from './support.mjs';

/** Each is put on a sound page, and must be reported. */
const FAULTS = {
    'a button has no name': '<button><svg width="9" height="9"></svg></button>',
    'a textbox has no name': '<input type="text">',
    'a link has no name': '<a href="/"></a>',
    'a image has no name': '<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" width="9" height="9">',
    'text is too faint': '<p style="color: #bbb; background: #fff">Faint</p>',
    'the page has 2 h1 headings': '<h1>Another</h1>',
    'an h4 follows an h1': '<h4>Too deep</h4>',
    'the id "twice" is used more than once': '<p id="twice">a</p><p id="twice">b</p>',
    'aria-describedby names nothing': '<p aria-describedby="nowhere">a</p>',
    'it takes focus but is hidden': '<div aria-hidden="true"><button>a</button></div>',
    'a list holds something that is not an item': '<ul><div>a</div></ul>',
};

void test('the accessibility check sees each fault it is there for', async () => {
    const page = await openPage();

    for (const [problem, html] of Object.entries(FAULTS)) {
        await page.goto('/login');
        await page.see('Log in');
        assert.deepEqual(await accessibilityProblems(page), []);
        await page.run((html) => document.querySelector('main').insertAdjacentHTML('beforeend', html), html);

        const found = await accessibilityProblems(page);
        assert.ok(
            found.some((each) => each.startsWith(problem)),
            `"${problem}" was not reported, only ${JSON.stringify(found)}`,
        );
    }
});
