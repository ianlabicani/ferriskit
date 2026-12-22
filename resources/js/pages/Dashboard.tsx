import { Head, usePage } from '@inertiajs/react';
import { PlaceholderPattern } from '@/components/ui/placeholder-pattern';
import { show as dashboard } from '@/routes/dashboard';

const card = 'relative overflow-hidden rounded-xl border border-sidebar-border/70 dark:border-sidebar-border';
const pattern = 'absolute inset-0 size-full stroke-foreground/20';

export default function Dashboard() {
    const { auth } = usePage().props;

    return (
        <div className="flex h-full flex-1 flex-col gap-4 overflow-x-auto rounded-xl p-4">
            <Head title="Dashboard" />
            <h1 className="sr-only">Dashboard</h1>
            <p className="text-sm text-muted-foreground">Signed in as {auth.user?.name}.</p>
            <div className="grid auto-rows-min gap-4 md:grid-cols-3">
                {[1, 2, 3].map((tile) => (
                    <div key={tile} className={`${card} aspect-video`}>
                        <PlaceholderPattern className={pattern} />
                    </div>
                ))}
            </div>
            <div className={`${card} min-h-[100vh] flex-1 md:min-h-min`}>
                <PlaceholderPattern className={pattern} />
            </div>
        </div>
    );
}

Dashboard.layout = {
    breadcrumbs: [{ title: 'Dashboard', href: dashboard() }],
};
