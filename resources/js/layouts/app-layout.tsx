import type { ReactNode } from 'react';
import { AppContent } from '@/components/app-content';
import { AppShell } from '@/components/app-shell';
import { AppSidebar } from '@/components/app-sidebar';
import { AppSidebarHeader } from '@/components/app-sidebar-header';
import { SkipLink } from '@/components/skip-link';
import type { BreadcrumbItem } from '@/types/navigation';

/**
 * The signed-in shell: sidebar, breadcrumbs, content. `app.tsx` applies it; a page passes its
 * breadcrumbs with `Page.layout = { breadcrumbs: [...] }`.
 */
export default function AppLayout({
    breadcrumbs = [],
    children,
}: {
    breadcrumbs?: BreadcrumbItem[];
    children: ReactNode;
}) {
    return (
        <AppShell>
            <SkipLink />
            <AppSidebar />
            <AppContent id="main-content" tabIndex={-1} className="min-w-0 overflow-x-clip">
                <AppSidebarHeader breadcrumbs={breadcrumbs} />
                {children}
            </AppContent>
        </AppShell>
    );
}
