import { usePage } from '@inertiajs/react';
import { AppLayout } from '@/layouts/app-layout';

export default function Dashboard() {
    const { auth } = usePage().props;

    return (
        <AppLayout title="Dashboard">
            <p className="text-muted-foreground">Signed in as {auth.user?.name}.</p>
        </AppLayout>
    );
}
