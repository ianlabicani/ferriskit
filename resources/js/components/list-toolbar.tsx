import { router } from '@inertiajs/react';
import { useRef, useState, type ReactNode } from 'react';
import { Input } from '@/components/ui/input';
import type { RouteDefinition } from '@/lib/route';

type Query = Record<string, string | number | undefined>;

/**
 * The search box above a list. Typing reloads the page with `search` in the query string (back to
 * page one), keeping the other filters in `query`. `children` holds extra filters and actions.
 */
export function ListToolbar({
    route,
    search,
    placeholder,
    query = {},
    children,
}: {
    route: (options?: { query?: Query }) => RouteDefinition;
    search: string | null;
    placeholder: string;
    query?: Query;
    children?: ReactNode;
}) {
    const [value, setValue] = useState(search ?? '');
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

    const searchFor = (next: string) => {
        setValue(next);
        clearTimeout(timer.current);
        timer.current = setTimeout(() => {
            router.get(
                route({ query: { ...query, search: next || undefined } }).url,
                {},
                { preserveState: true, replace: true },
            );
        }, 300);
    };

    return (
        <div className="flex flex-wrap items-center gap-2">
            <Input
                type="search"
                value={value}
                onChange={(event) => searchFor(event.target.value)}
                placeholder={placeholder}
                aria-label={placeholder}
                className="max-w-xs"
            />
            {children}
        </div>
    );
}
