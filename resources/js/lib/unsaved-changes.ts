import { router } from '@inertiajs/react';

const forms = new Set<symbol>();
let stopListening: (() => void) | null = null;

/** The browser's own prompt: a visit must be allowed or refused at once, so a dialog cannot ask. */
export function confirmDiscard(): boolean {
    return window.confirm('You have unsaved changes. Leave without saving?');
}

function listen(): () => void {
    const askBeforeUnload = (event: BeforeUnloadEvent) => event.preventDefault();

    window.addEventListener('beforeunload', askBeforeUnload);

    const stopVisits = router.on('before', (event) => {
        const { visit } = event.detail;
        const isBackground = visit.prefetch || visit.only.length > 0 || visit.except.length > 0;
        const keepsPage = visit.preserveState === true && visit.url.pathname === window.location.pathname;

        // A visit to another origin becomes a page load, where beforeunload asks.
        if (visit.method !== 'get' || isBackground || keepsPage || visit.url.origin !== window.location.origin) {
            return;
        }

        if (!confirmDiscard()) {
            event.preventDefault();
        }
    });

    return () => {
        window.removeEventListener('beforeunload', askBeforeUnload);
        stopVisits();
    };
}

/**
 * Ask before the page is left, until the returned function is called. Several forms on a page
 * share one question.
 */
export function holdUnsavedChanges(): () => void {
    const form = Symbol('form');

    forms.add(form);
    stopListening ??= listen();

    return () => {
        forms.delete(form);

        if (forms.size === 0) {
            stopListening?.();
            stopListening = null;
        }
    };
}
