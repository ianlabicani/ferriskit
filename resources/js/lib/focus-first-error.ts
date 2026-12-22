import { router } from '@inertiajs/react';

const RETRY_MS = 50;
const MAX_TRIES = 10;

/** The first invalid field that can take focus; an open dialog's come first, as it traps focus. */
function firstInvalidField(): HTMLElement | null {
    const scope = document.querySelector('[role="dialog"][data-state="open"]') ?? document;

    return scope.querySelector<HTMLElement>(':is(input, textarea, select, button)[aria-invalid="true"]:not(:disabled)');
}

/**
 * After a submit fails validation, move focus to the first field marked `aria-invalid`, so the
 * user lands on what to fix and a screen reader reads its error.
 */
export function focusFirstErrorAfterSubmit(): void {
    let failed = false;

    // Inertia renders the errors in a React transition, which ends some time after its events, so
    // look for the field a few times rather than once.
    const focusWhenRendered = (triesLeft: number): void => {
        window.setTimeout(() => {
            const field = firstInvalidField();

            if (field) {
                field.focus();
            } else if (triesLeft > 1) {
                focusWhenRendered(triesLeft - 1);
            }
        }, RETRY_MS);
    };

    router.on('error', () => {
        failed = true;
    });

    // A form may disable its fields until the visit finishes.
    router.on('finish', () => {
        if (failed) {
            failed = false;
            focusWhenRendered(MAX_TRIES);
        }
    });
}
