import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { initializeTheme } from '@/hooks/use-appearance';
import { focusFirstErrorAfterSubmit } from '@/lib/focus-first-error';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings-layout';

void createInertiaApp({
    serverHead: true,
    layout: (name) => {
        switch (true) {
            case name === 'Dashboard':
                return AppLayout;
            case name.startsWith('Settings/'):
                return [AppLayout, SettingsLayout];
            default:
                return null;
        }
    },
    withApp(app) {
        return (
            <TooltipProvider delayDuration={0}>
                {app}
                <Toaster />
            </TooltipProvider>
        );
    },
    progress: {
        color: '#F53003',
    },
});

initializeTheme();
focusFirstErrorAfterSubmit();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
