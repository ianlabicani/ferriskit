import { Head, usePage } from '@inertiajs/react';
import { ArrowLeft, Home, RefreshCw } from 'lucide-react';
import AppLogoIcon from '@/components/app-logo-icon';
import { Button } from '@/components/ui/button';
import { errorPageContent } from '@/lib/error-page';

/** The framework renders this for an error response. The shared props may be missing, so `name` can be too. */
export default function Error({ error }: { error: { status: number; message: string } }) {
    const { name } = usePage().props as { name?: string };
    const { title, description, canRetry } = errorPageContent(error.status);

    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-8 bg-background p-6 text-center">
            <Head title={title} />
            <AppLogoIcon className="size-9 fill-current" />
            <div className="space-y-2">
                <p className="text-sm text-muted-foreground tabular-nums">{error.status}</p>
                <h1 className="text-xl font-medium text-balance">{title}</h1>
                <p className="text-sm text-balance text-muted-foreground">{description}</p>
            </div>
            <div className="flex flex-wrap items-center justify-center gap-3">
                {canRetry && (
                    <Button type="button" onClick={() => window.location.reload()}>
                        <RefreshCw aria-hidden="true" />
                        Try again
                    </Button>
                )}
                <Button variant={canRetry ? 'outline' : 'default'} asChild>
                    {/* A full page load: after an error the app's own state may be broken. */}
                    <a href="/">
                        <Home aria-hidden="true" />
                        Back to {name ?? 'the home page'}
                    </a>
                </Button>
                <Button type="button" variant="ghost" onClick={() => window.history.back()}>
                    <ArrowLeft aria-hidden="true" />
                    Go back
                </Button>
            </div>
        </main>
    );
}
