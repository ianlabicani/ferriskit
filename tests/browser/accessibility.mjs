// What a browser can tell about a page's accessibility with nothing to install: the tree Chrome gives
// a screen reader, the page's structure, and its contrast. A pass is not proof; see `.ai/rules/tests.md`.

/** Roles a user acts on or is told about by name, so an unnamed one says nothing. */
const NAMED = new Set([
    'button',
    'checkbox',
    'combobox',
    'dialog',
    'alertdialog',
    'heading',
    'image',
    'img',
    'link',
    'listbox',
    'menuitem',
    'menuitemcheckbox',
    'menuitemradio',
    'option',
    'radio',
    'searchbox',
    'slider',
    'spinbutton',
    'switch',
    'tab',
    'textbox',
]);

/** Every problem found, each naming its element. */
export async function accessibilityProblems(page) {
    // Text that is still fading in is faint. An endless animation is not waited for.
    await page.run(() =>
        Promise.all(
            document
                .getAnimations()
                .filter((each) => Number.isFinite(each.effect.getComputedTiming().endTime))
                .map((each) => each.finished.catch(() => null)),
        ).then(() => null),
    );
    return [...(await unnamed(page)), ...(await page.run(brokenStructure)), ...(await page.run(faintText))];
}

async function unnamed(page) {
    const { nodes } = await page.send('Accessibility.getFullAXTree');
    const silent = nodes.filter(
        ({ ignored, role, name }) => !ignored && NAMED.has(role?.value) && !name?.value?.trim(),
    );

    const problems = await Promise.all(
        silent.map(async ({ role, backendDOMNodeId }) => {
            const { outerHTML } = await page.send('DOM.getOuterHTML', { backendNodeId: backendDOMNodeId });
            // An icon drawn beside its text; Chrome alone calls a plain svg an image.
            const icon = outerHTML.startsWith('<svg') && !/^<svg[^>]* role=/.test(outerHTML);
            return icon ? null : `a ${role.value} has no name: ${outerHTML.slice(0, 160)}`;
        }),
    );
    return problems.filter((problem) => problem !== null);
}

/** Runs in the page. */
function brokenStructure() {
    const problems = [];
    const all = (selector) => [...document.querySelectorAll(selector)];
    const show = (element) => element.outerHTML.slice(0, 160);

    if (!document.documentElement.lang) {
        problems.push('the page does not say its language');
    }
    if (!document.title.trim()) {
        problems.push('the page has no title');
    }
    if (all('main').length !== 1) {
        problems.push(`the page has ${all('main').length} main landmarks, not one`);
    }
    if (all('h1').length !== 1) {
        problems.push(`the page has ${all('h1').length} h1 headings, not one`);
    }
    const levels = all('h1, h2, h3, h4, h5, h6').map((heading) => Number(heading.tagName[1]));
    levels.forEach((level, i) => {
        if (i > 0 && level > levels[i - 1] + 1) {
            problems.push(`an h${level} follows an h${levels[i - 1]}`);
        }
    });
    const ids = all('[id]').map((element) => element.id);
    for (const id of new Set(ids.filter((id, i) => ids.indexOf(id) !== i))) {
        problems.push(`the id "${id}" is used more than once`);
    }
    for (const attribute of ['aria-labelledby', 'aria-describedby', 'for']) {
        for (const element of all(`[${attribute}]`)) {
            const missing = element
                .getAttribute(attribute)
                .split(/\s+/)
                .filter((id) => id && !document.getElementById(id));
            if (missing.length > 0) {
                problems.push(`${attribute} names nothing on the page (${missing.join(' ')}): ${show(element)}`);
            }
        }
    }
    for (const hidden of all('[aria-hidden=true] :is(a[href], button, input, select, textarea):not([tabindex="-1"])')) {
        if (hidden.checkVisibility() && !hidden.disabled) {
            problems.push(`it takes focus but is hidden from screen readers: ${show(hidden)}`);
        }
    }
    for (const list of all('ul, ol')) {
        const stray = [...list.children].find((child) => !['LI', 'SCRIPT', 'TEMPLATE'].includes(child.tagName));
        if (stray && !list.hasAttribute('role')) {
            problems.push(`a list holds something that is not an item: ${show(stray)}`);
        }
    }
    return problems;
}

/** Runs in the page. WCAG AA's contrast, over plain backgrounds; it does not see images or gradients. */
function faintText() {
    const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    /** The colour seen where these are painted over each other, whatever notation each is in. */
    const seen = (layers) => {
        for (const [colour, opacity] of [['white', 1], ...layers]) {
            pen.globalAlpha = opacity;
            pen.fillStyle = colour;
            pen.fillRect(0, 0, 1, 1);
        }
        return [...pen.getImageData(0, 0, 1, 1).data].slice(0, 3);
    };
    const luminance = (rgb) => {
        const [r, g, b] = rgb.map((c) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4));
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const problems = [];

    for (const element of document.body.querySelectorAll('*')) {
        const text = [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.data.trim());
        const box = element.getBoundingClientRect();
        // Text of one pixel is for screen readers, and a disabled control is exempt.
        if (!text || box.width <= 1 || !element.checkVisibility({ opacityProperty: true, visibilityProperty: true })) {
            continue;
        }
        if (element.closest('script, style, :disabled, [aria-disabled=true], [data-disabled]')) {
            continue;
        }
        const behind = [];
        let opacity = 1;
        for (let each = element; each; each = each.parentElement) {
            const style = getComputedStyle(each);
            behind.unshift([style.backgroundColor, 1]);
            opacity *= Number(style.opacity);
        }
        const { color, fontSize, fontWeight } = getComputedStyle(element);
        const [light, dark] = [seen(behind), seen([...behind, [color, opacity]])].map(luminance).sort((a, b) => b - a);
        const ratio = (light + 0.05) / (dark + 0.05);
        const size = parseFloat(fontSize);
        const needed = size >= 24 || (size >= 18.66 && Number(fontWeight) >= 700) ? 3 : 4.5;
        if (ratio < needed) {
            problems.push(
                `text is too faint, ${ratio.toFixed(2)} where ${needed} is needed: ${element.outerHTML.slice(0, 200)}`,
            );
        }
    }
    return problems;
}
