// The app follows .ai/rules/design.md, and each check refuses code that breaks it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { contrastViolations, frontendFiles, luminance, parse, rules } from './frontend-rules.mjs';

const css = readFileSync('resources/css/app.css', 'utf8');
const app = frontendFiles().map((file) => parse(file));
const check = (rule, source) => rules[rule](parse('resources/js/pages/Fixture.tsx', source));

await test('the checks see the app', () => {
    assert.ok(app.some(({ file }) => file === 'resources/js/pages/Settings/Profile.tsx'));
});

for (const [name, rule] of Object.entries(rules)) {
    await test(`the app passes ${name}`, () => assert.deepEqual(app.flatMap(rule), []));
}

await test('the theme is readable, light and dark', () => assert.deepEqual(contrastViolations(css), []));

await test('a colour outside the theme is refused, in any string', () => {
    const found = check(
        'offTheme',
        'const a = cn("text-green-600", on && `p-1 bg-[#fff] ${b} hover:bg-white`); // text-red-500\n<p className="transition-all bg-clip-text text-success" />',
    );
    assert.equal(found.length, 5);
    assert.match(found[0], /Fixture\.tsx:1: text-green-600: use a theme colour/);
});

await test('a named text control without its error is refused', () => {
    assert.equal(check('unlinkedFields', '<Input name="email" />').length, 1);
    assert.deepEqual(check('unlinkedFields', '<Input {...control} type="email" />'), []);
    assert.deepEqual(check('unlinkedFields', '<Input name="id" type="hidden" />'), []);
});

await test('a bare file input is refused', () => {
    assert.equal(check('bareFileInputs', '<Input type="file" />').length, 1);
    assert.equal(check('bareFileInputs', '<Input type={"file"} />').length, 1);
});

await test('an edit form that can submit unchanged is refused', () => {
    assert.equal(check('submitsUnchanged', '<Form><Input defaultValue={name} /></Form>').length, 1);
    assert.equal(check('submitsUnchanged', 'const form = useForm({ roles });').length, 1);
    assert.deepEqual(check('submitsUnchanged', '<Form><Input type="password" /></Form>'), []);
});

await test('a form that loses its changes is refused', () => {
    assert.equal(check('losesChanges', '<Button disabled={!form.isDirty} />').length, 1);
    assert.equal(check('losesChanges', '<Dialog><UnsavedChanges when={isDirty} /></Dialog>').length, 1);
    assert.deepEqual(check('losesChanges', '<form><UnsavedChanges when={isDirty} /></form>'), []);
});

await test('contrast below the minimum, or a colour it cannot read, is refused', () => {
    assert.equal(luminance('#ffffff'), 1);
    assert.match(
        contrastViolations(css.replace(/--success: [^;]+;/, '--success: oklch(0.9 0.1 150);')).join('\n'),
        /light: --success on --background is/,
    );
    assert.match(contrastViolations(css.replace(/--ring: [^;]+;/, '--ring: red;')).join('\n'), /--ring is missing/);
});

await test('a permission looked up by name is refused, and an ability or a form value is not', () => {
    for (const source of [
        "auth.permissions.includes('manage roles resource')",
        'user?.permissions?.some((p) => p.name === "publish posts")',
        "['manage roles resource', 'assign roles'].includes(permission)",
        'if (auth.permissions.length) {}',
    ]) {
        assert.notEqual(check('permissionNames', source).length, 0, source);
    }
    for (const source of [
        '<>{can.update && <EditRoleDialog role={role} />}</>',
        'form.data.permissions.includes(permissionId)',
        'permissions.map((permission) => permission.name)',
    ]) {
        assert.deepEqual(check('permissionNames', source), [], source);
    }
});

await test('the primitives pair the destructive colours too', () => {
    const files = frontendFiles({ primitives: true });
    assert.ok(files.includes('resources/js/components/ui/button.tsx'));
    assert.deepEqual(files.map((file) => parse(file)).flatMap(rules.destructivePairs), []);
});

await test('a destructive colour with the wrong partner is refused', () => {
    for (const classes of [
        'border text-destructive-foreground',
        'text-destructive-foreground focus:bg-destructive/10',
        'bg-destructive text-white',
    ]) {
        assert.equal(check('destructivePairs', `const x = '${classes}';`).length, 1, classes);
    }
    for (const classes of [
        'text-destructive bg-destructive/5',
        'bg-destructive text-destructive-foreground hover:bg-destructive/90',
    ]) {
        assert.deepEqual(check('destructivePairs', `const x = '${classes}';`), [], classes);
    }
});

await test('a token that names a brand colour is followed to it', () => {
    const branded = (brand) =>
        css
            .replace(/^@theme[^{]*\{/m, (open) => `${open}\n    --color-brand: ${brand};`)
            .replace(/--primary: [^;]+;/, '--primary: var(--color-brand);');

    assert.deepEqual(contrastViolations(branded('#0b7a41')), []);
    assert.equal(contrastViolations(branded('#2bd97c')).length, 1);
});
