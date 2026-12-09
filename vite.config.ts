import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

function primitive(element: string, component: string, file: string) {
    return {
        element,
        message: `use <${component}> from '@/components/ui/${file}' instead of <${element}>; see .ai/rules/js.md`,
    };
}

export default defineConfig({
    lint: {
        // The fixtures break the rules below on purpose; scripts/lint-rules.test.mjs sets LINT_FIXTURES to lint them.
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            ...(process.env.LINT_FIXTURES ? [] : ['resources/js/__lint_fixtures__/**']),
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        // See .ai/rules/js.md.
        overrides: [
            {
                files: ['resources/js/**/*.{ts,tsx}'],
                excludeFiles: ['resources/js/components/ui/**'],
                plugins: ['react'],
                rules: {
                    'react/forbid-elements': [
                        'error',
                        {
                            forbid: [
                                primitive('button', 'Button', 'button'),
                                primitive('input', 'Input', 'input'),
                                primitive('label', 'Label', 'label'),
                                primitive('select', 'Select', 'select'),
                                primitive('textarea', 'Input', 'input'),
                                primitive('table', 'Table', 'table'),
                                primitive('dialog', 'Dialog', 'dialog'),
                            ],
                        },
                    ],
                    'max-lines': ['error', { max: 400, skipBlankLines: true, skipComments: true }],
                },
            },
            {
                files: ['resources/js/pages/**', 'resources/js/__lint_fixtures__/pages/**'],
                rules: { 'max-lines': ['error', { max: 200, skipBlankLines: true, skipComments: true }] },
            },
        ],
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Generated files keep their generator's layout; tests check they are current.
        ignorePatterns: ['**/*.md', 'resources/views/**', 'resources/js/types/generated.ts', 'resources/js/routes/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
