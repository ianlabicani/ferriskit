import { useRef } from 'react';
import { confirmDiscard } from '@/lib/unsaved-changes';

/**
 * Asks before Escape, a click outside, or a Cancel button closes a dialog whose form has changes.
 * Give `onOpenChange` to the `Dialog` and `track` to the form's `UnsavedChanges`. After a
 * successful save, close the dialog with your own setter, which does not ask.
 */
export function useUnsavedChanges(setOpen: (open: boolean) => void) {
    // A ref, so closing right after the first keystroke already sees the change.
    const hasChanges = useRef(false);

    const onOpenChange = (open: boolean): void => {
        if (open || !hasChanges.current || confirmDiscard()) {
            setOpen(open);
        }
    };

    const track = (changed: boolean): void => {
        hasChanges.current = changed;
    };

    return { onOpenChange, track };
}
