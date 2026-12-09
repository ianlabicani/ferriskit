import { Head, Link, usePage } from '@inertiajs/react';
import { KeyRound, LayoutGrid, LogOut, Settings, ShieldCheck, Users } from 'lucide-react';
import type { ReactNode } from 'react';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { Toaster } from '@/components/ui/sonner';
import { show as dashboard } from '@/routes/dashboard';
import { destroy as logout } from '@/routes/sessions';
import { edit as profile } from '@/routes/settings/profile';
import { index as permissions } from '@/routes/settings/permissions';
import { index as roles } from '@/routes/settings/roles';
import { index as users } from '@/routes/settings/users';

export function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { name, auth } = usePage().props;

    return (
        <SidebarProvider>
            <Head title={title} />
            <Sidebar>
                <SidebarHeader className="px-4 py-3 font-semibold">{name}</SidebarHeader>
                <SidebarContent>
                    <SidebarGroup>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton asChild>
                                    <Link href={dashboard()}>
                                        <LayoutGrid />
                                        Dashboard
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarGroup>
                    {(auth.can.viewRoles || auth.can.viewPermissions || auth.can.viewUsers) && (
                        <SidebarGroup>
                            <SidebarGroupLabel>Settings</SidebarGroupLabel>
                            <SidebarMenu>
                                {auth.can.viewRoles && (
                                    <SidebarMenuItem>
                                        <SidebarMenuButton asChild>
                                            <Link href={roles()}>
                                                <ShieldCheck />
                                                Roles
                                            </Link>
                                        </SidebarMenuButton>
                                    </SidebarMenuItem>
                                )}
                                {auth.can.viewUsers && (
                                    <SidebarMenuItem>
                                        <SidebarMenuButton asChild>
                                            <Link href={users()}>
                                                <Users />
                                                Users
                                            </Link>
                                        </SidebarMenuButton>
                                    </SidebarMenuItem>
                                )}
                                {auth.can.viewPermissions && (
                                    <SidebarMenuItem>
                                        <SidebarMenuButton asChild>
                                            <Link href={permissions()}>
                                                <KeyRound />
                                                Permissions
                                            </Link>
                                        </SidebarMenuButton>
                                    </SidebarMenuItem>
                                )}
                            </SidebarMenu>
                        </SidebarGroup>
                    )}
                </SidebarContent>
                <SidebarFooter>
                    <SidebarGroupLabel>{auth.user?.email}</SidebarGroupLabel>
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <SidebarMenuButton asChild>
                                <Link href={profile()}>
                                    <Settings />
                                    Settings
                                </Link>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                        <SidebarMenuItem>
                            <SidebarMenuButton asChild>
                                <Link href={logout()} as="button">
                                    <LogOut />
                                    Log out
                                </Link>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    </SidebarMenu>
                </SidebarFooter>
            </Sidebar>
            <SidebarInset>
                <header className="flex h-14 items-center gap-2 border-b px-4">
                    <SidebarTrigger />
                    <h1 className="font-medium">{title}</h1>
                </header>
                <main className="flex flex-1 flex-col gap-6 p-6">{children}</main>
            </SidebarInset>
            <Toaster />
        </SidebarProvider>
    );
}
