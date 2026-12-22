import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

/** What the server flashes once under `key` while this page is open, kept until it is dismissed. */
export function useFlashed<T>(key: string): [T | null, () => void] {
    const [flashed, setFlashed] = useState<T | null>(null);

    useEffect(() => {
        return router.on('flash', (event) => {
            const value = (event as CustomEvent).detail?.flash?.[key] as T | undefined;

            if (value) {
                setFlashed(value);
            }
        });
    }, [key]);

    return [flashed, () => setFlashed(null)];
}
