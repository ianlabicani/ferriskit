// The checks behind .ai/rules/design.md that oxlint has no rule for. They read the syntax tree, so a
// comment or a string that mentions an element is not mistaken for one.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import ts from 'typescript';

const PREFIX =
    '(?:bg|text|border(?:-[trblxyse])?|ring(?:-offset)?|stroke|fill|from|via|to|decoration|outline|divide(?:-[xy])?|shadow|accent|caret|placeholder)';
const NAMED =
    '(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\\d{2,3}|black|white';

/** Classes that step outside the theme, with what to do instead. */
const OFF_THEME = [
    [
        new RegExp(`(?<![\\w-])${PREFIX}-(?:${NAMED})(?![\\w-])`, 'g'),
        'use a theme colour from resources/css/app.css, such as text-muted-foreground, text-success, or bg-destructive/5',
    ],
    [
        new RegExp(`(?<![\\w-])${PREFIX}-\\[(?:#|rgb|hsl|oklch)[^\\]]*\\]`, 'g'),
        'add the colour to resources/css/app.css as a token, with a light and a dark value',
    ],
    [/(?<![\w-])bg-clip-text(?![\w-])/g, 'gradient text has no checked contrast; use text-foreground'],
    [/(?<![\w-])transition-all(?![\w-])/g, 'name what changes, such as transition-colors or transition-transform'],
];

/** Files that need fixed colours, with the reason. */
const THEME_EXCEPTIONS = new Map([
    ['resources/js/pages/Welcome.tsx', "the starter's own welcome page, replaced by each project"],
    ['resources/js/welcome/artwork.tsx', "the starter's welcome artwork, replaced with it"],
    ['resources/js/pages/Dev/Mailbox/Show.tsx', 'an email is drawn on the white a mail client gives it'],
]);

/** The array methods a page could look a permission up with. */
const LIST_CHECKS = new Set(['includes', 'indexOf', 'some', 'every', 'find', 'findIndex', 'filter']);

const TEXT_CONTROLS = new Set(['Input', 'PasswordInput', 'Textarea', 'InputOTP', 'FileDropzone']);

/** Every hand-written file below resources/js, except fixtures and tests. */
export function frontendFiles({ primitives = false } = {}) {
    return readdirSync('resources/js', { recursive: true })
        .map((file) => join('resources/js', file))
        .filter(
            (file) =>
                /\.tsx?$/.test(file) &&
                !file.endsWith('.test.ts') &&
                !/resources\/js\/(routes|__lint_fixtures__)\/|types\/generated\.ts$/.test(file) &&
                (primitives || !file.startsWith('resources/js/components/ui/')),
        )
        .sort();
}

export function parse(file, source = readFileSync(file, 'utf8')) {
    const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true);
    const nodes = [];
    const visit = (node) => {
        nodes.push(node);
        ts.forEachChild(node, visit);
    };
    visit(tree);

    return {
        file,
        nodes,
        at: (node) => `${file}:${tree.getLineAndCharacterOfPosition(node.getStart(tree)).line + 1}`,
    };
}

const isElement = (node) => ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node);
const elements = ({ nodes }, name) => nodes.filter((node) => isElement(node) && node.tagName.getText() === name);
const attribute = (element, name) =>
    element.attributes.properties.find((property) => ts.isJsxAttribute(property) && property.name.getText() === name);
const attributeText = (element, name) => {
    let value = attribute(element, name)?.initializer;
    if (value && ts.isJsxExpression(value)) value = value.expression;
    return value && ts.isStringLiteralLike(value) ? value.text : undefined;
};
const calls = ({ nodes }, name) =>
    nodes.filter((node) => ts.isCallExpression(node) && node.expression.getText() === name);
const mentions = ({ nodes }, name) => nodes.some((node) => ts.isIdentifier(node) && node.text === name);

const texts = ({ nodes }) =>
    nodes.filter(
        (node) => ts.isStringLiteralLike(node) || ts.isTemplateHead(node) || ts.isTemplateMiddleOrTemplateTail(node),
    );

function offTheme(parsed) {
    if (THEME_EXCEPTIONS.has(parsed.file)) return [];

    return texts(parsed).flatMap((node) =>
        OFF_THEME.flatMap(([pattern, instead]) =>
            [...node.text.matchAll(pattern)].map(([found]) => `${parsed.at(node)}: ${found}: ${instead}`),
        ),
    );
}

/** `--destructive-foreground` is readable only on solid `--destructive`, and is the only colour that is. */
function destructivePairs(parsed) {
    return texts(parsed).flatMap((node) => {
        const filled = /(?<![\w:\]-])bg-destructive(?![\w/-])/.test(node.text);
        const onFilled = node.text.includes('text-destructive-foreground');
        if (filled === onFilled) return [];

        return filled
            ? [`${parsed.at(node)}: bg-destructive without text-destructive-foreground, the text colour made for it`]
            : [
                  `${parsed.at(node)}: text-destructive-foreground without bg-destructive behind it; use text-destructive`,
              ];
    });
}

function unlinkedFields(parsed) {
    return [...TEXT_CONTROLS]
        .flatMap((name) => elements(parsed, name))
        .filter(
            (element) =>
                attribute(element, 'name') &&
                !attribute(element, 'aria-describedby') &&
                attributeText(element, 'type') !== 'hidden',
        )
        .map(
            (element) =>
                `${parsed.at(element)}: <${element.tagName.getText()}> has no error tied to it; wrap it in FormField, or set aria-invalid and aria-describedby`,
        );
}

function bareFileInputs(parsed) {
    if (parsed.file === 'resources/js/components/file-dropzone.tsx') return [];

    return elements(parsed, 'Input')
        .filter((element) => attributeText(element, 'type') === 'file')
        .map((element) => `${parsed.at(element)}: a bare file input; use FileDropzone from @/components/file-dropzone`);
}

/** A page that looks a permission up by name repeats the policy's rule, and misses it when it changes. */
function permissionNames(parsed) {
    const fix = 'send the page an ability its policy answered, such as can.update, and read that';
    const shared = parsed.nodes.filter(
        (node) => ts.isPropertyAccessExpression(node) && /\bauth\??\.permissions$/.test(node.getText()),
    );
    const lookups = parsed.nodes.filter((node) => {
        if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)) return false;
        const list = node.expression.expression;
        const [wanted] = node.arguments;
        if (!LIST_CHECKS.has(node.expression.name.text) || !wanted) return false;

        return (
            (/\bpermissions$/.test(list.getText()) && /['"`]/.test(wanted.getText())) ||
            (ts.isArrayLiteralExpression(list) && /\bpermission(\.name)?$/.test(wanted.getText()))
        );
    });

    return [...shared, ...lookups].map((node) => `${parsed.at(node)}: decides by a permission's name; ${fix}`);
}

/** A form that starts from saved values is an edit form, so its save button waits for a change. */
function submitsUnchanged(parsed) {
    const edits = calls(parsed, 'useForm')[0] ?? parsed.nodes.find((n) => isElement(n) && attribute(n, 'defaultValue'));
    const isForm = calls(parsed, 'useForm').length > 0 || elements(parsed, 'Form').length > 0;

    return edits && isForm && !mentions(parsed, 'isDirty')
        ? [`${parsed.at(edits)}: this form can submit unchanged; disable its button with \`processing || !isDirty\``]
        : [];
}

function losesChanges(parsed) {
    if (!mentions(parsed, 'isDirty')) return [];
    if (elements(parsed, 'UnsavedChanges').length === 0) {
        return [
            `${parsed.file}: leaving discards the form's changes without asking; render <UnsavedChanges when={isDirty && !processing} /> inside the form`,
        ];
    }

    return elements(parsed, 'Dialog').length > 0 && calls(parsed, 'useUnsavedChanges').length === 0
        ? [`${parsed.file}: closing the dialog discards the form's changes without asking; use useUnsavedChanges`]
        : [];
}

export const rules = {
    offTheme,
    destructivePairs,
    unlinkedFields,
    bareFileInputs,
    submitsUnchanged,
    losesChanges,
    permissionNames,
};

/** The least contrast (WCAG 2.2: 4.5 for text, 3 for a focus ring) of each token on what it sits on.
 * @type {[token: string, surfaces: string[], minimum: number][]}
 */
const CONTRAST = [
    ['foreground', ['background', 'muted'], 4.5],
    ['card-foreground', ['card'], 4.5],
    ['popover-foreground', ['popover'], 4.5],
    ['primary-foreground', ['primary'], 4.5],
    ['secondary-foreground', ['secondary'], 4.5],
    ['accent-foreground', ['accent'], 4.5],
    ['muted-foreground', ['background', 'card', 'popover', 'muted'], 4.5],
    ['destructive', ['background', 'card', 'popover'], 4.5],
    ['destructive-foreground', ['destructive'], 4.5],
    ['success', ['background', 'card', 'popover'], 4.5],
    ['sidebar-foreground', ['sidebar'], 4.5],
    ['sidebar-primary-foreground', ['sidebar-primary'], 4.5],
    ['sidebar-accent-foreground', ['sidebar-accent'], 4.5],
    ['ring', ['background', 'card', 'popover'], 3],
    ['sidebar-ring', ['sidebar'], 3],
];

function tokens(css, selector) {
    const block = css.match(new RegExp(`^${selector.replace('.', '\\.')}\\s*\\{([^}]*)\\}`, 'm'))?.[1] ?? '';
    return Object.fromEntries([...block.matchAll(/--([\w-]+):\s*([^;]+);/g)].map(([, name, value]) => [name, value]));
}

/** Follows a token that names another, such as `var(--color-brand)`, to its colour. */
function resolved(value, values) {
    for (let depth = 0; depth < 5; depth++) {
        const name = value?.trim().match(/^var\(--([\w-]+)\)$/)?.[1];
        if (!name) break;
        value = values[name];
    }
    return value;
}

/** Relative luminance as WCAG defines it, or null for a format this cannot read. */
export function luminance(colour = '') {
    const hex = colour.trim().match(/^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i);
    if (hex) {
        const [r, g, b] = hex.slice(1).map((channel) => {
            const value = parseInt(channel, 16) / 255;
            return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    }

    const oklch = colour.trim().match(/^oklch\(\s*([\d.]+)(%?)\s+([\d.]+)\s+([\d.]+)\s*\)$/);
    if (!oklch) return null;

    const lightness = Number(oklch[1]) / (oklch[2] ? 100 : 1);
    const hue = (Number(oklch[4]) * Math.PI) / 180;
    const a = Number(oklch[3]) * Math.cos(hue);
    const b = Number(oklch[3]) * Math.sin(hue);
    // OKLab to linear sRGB: https://bottosson.github.io/posts/oklab/
    const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
    const clamp = (value) => Math.min(1, Math.max(0, value));

    return (
        0.2126 * clamp(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s) +
        0.7152 * clamp(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s) +
        0.0722 * clamp(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s)
    );
}

export function contrastViolations(css) {
    const light = { ...tokens(css, '@theme'), ...tokens(css, ':root') };
    const themes = { light, dark: { ...light, ...tokens(css, '.dark') } };

    return Object.entries(themes).flatMap(([theme, values]) =>
        CONTRAST.flatMap(([token, surfaces, minimum]) =>
            surfaces.flatMap((surface) => {
                const [front, back] = [token, surface].map((name) => luminance(resolved(values[name], values)));
                if (front === null || back === null) {
                    return [`${theme}: --${front === null ? token : surface} is missing or not oklch() or #rrggbb`];
                }
                const ratio = (Math.max(front, back) + 0.05) / (Math.min(front, back) + 0.05);
                return ratio < minimum
                    ? [
                          `${theme}: --${token} on --${surface} is ${ratio.toFixed(2)}:1, below ${minimum}:1; change its lightness`,
                      ]
                    : [];
            }),
        ),
    );
}
