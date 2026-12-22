import { useEffectEvent, useLayoutEffect } from 'react';
import { holdUnsavedChanges } from '@/lib/unsaved-changes';

type Props = {
    /** Whether the form has changes that are not being saved: `isDirty && !processing`. */
    when: boolean;
    /** In a dialog, `track` from `useUnsavedChanges`, so closing it asks too. */
    onChange?: (hasChanges: boolean) => void;
};

/**
 * Inside a form, asks before a link, a refresh, or closing the tab discards its changes. The
 * browser's Back button inside the app is not covered: Inertia has no event to stop it.
 */
export function UnsavedChanges({ when, onChange }: Props) {
    const report = useEffectEvent((hasChanges: boolean) => onChange?.(hasChanges));

    // Before the change is painted, so an Escape right after the first keystroke asks too.
    useLayoutEffect(() => {
        if (!when) {
            return;
        }

        const release = holdUnsavedChanges();
        report(true);

        return () => {
            release();
            report(false);
        };
    }, [when]);

    return null;
}
