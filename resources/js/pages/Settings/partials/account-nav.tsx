import { Link, usePage } from '@inertiajs/react';
import { cn } from '@/lib/utils';
import { edit as password } from '@/routes/settings/password';
import { edit as profile } from '@/routes/settings/profile';

/** Moves between the user's own settings pages. */
export function AccountNav() {
    const { url } = usePage();
    const links = [
        { label: 'Profile', route: profile() },
        { label: 'Password', route: password() },
    ];

    return (
        <nav className="flex gap-4 border-b text-sm">
            {links.map(({ label, route }) => (
                <Link
                    key={label}
                    href={route}
                    className={cn(
                        '-mb-px border-b-2 pb-2',
                        url.startsWith(route.url)
                            ? 'border-foreground font-medium'
                            : 'border-transparent text-muted-foreground',
                    )}
                >
                    {label}
                </Link>
            ))}
        </nav>
    );
}
