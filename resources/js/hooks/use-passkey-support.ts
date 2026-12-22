import { useSyncExternalStore } from 'react';
import { supportsPasskeys } from '@/lib/passkeys';

const never = () => () => {};

/** Whether this browser can use passkeys here; false while the server renders the page. */
export function usePasskeySupport(): boolean {
    return useSyncExternalStore(never, supportsPasskeys, () => false);
}
