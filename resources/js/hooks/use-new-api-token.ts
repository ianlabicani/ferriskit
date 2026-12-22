import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { NewApiToken } from '@/types/generated';

/** A token created on this page, whose secret the server flashes once, and a way to dismiss it. */
export function useNewApiToken(): [NewApiToken | null, () => void] {
    const [token, setToken] = useState<NewApiToken | null>(null);

    useEffect(() => {
        return router.on('flash', (event) => {
            const flash = (event as CustomEvent).detail?.flash;
            const created = flash?.newApiToken as NewApiToken | undefined;

            if (created) {
                setToken(created);
            }
        });
    }, []);

    return [token, () => setToken(null)];
}
