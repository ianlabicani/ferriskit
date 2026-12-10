import type { ReactNode } from 'react';
import { SidebarProvider } from '@/components/ui/sidebar';

/** Open unless the `sidebar_state` cookie (written by the sidebar itself) says it was collapsed. */
function sidebarWasOpen(): boolean {
    if (typeof document === 'undefined') {
        return true;
    }

    return !document.cookie.split('; ').includes('sidebar_state=false');
}

export function AppShell({ children }: { children: ReactNode }) {
    return <SidebarProvider defaultOpen={sidebarWasOpen()}>{children}</SidebarProvider>;
}
