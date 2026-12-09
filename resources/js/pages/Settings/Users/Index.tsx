import { router } from '@inertiajs/react';
import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { AppLayout } from '@/layouts/app-layout';
import { index } from '@/routes/settings/users';
import type { UserRoleIndexProps } from '@/types/generated';
import { UsersTable } from './partials/users-table';

const ALL = 'all';

export default function UsersIndex({ users, pagination, roles, filters }: UserRoleIndexProps) {
    const filterByRole = (value: string) =>
        router.get(
            index({ query: { search: filters.search ?? undefined, role: value === ALL ? undefined : value } }).url,
            {},
            { preserveState: true, replace: true },
        );

    return (
        <AppLayout title="Users">
            <ListToolbar
                route={index}
                search={filters.search}
                placeholder="Search by name or email"
                query={{ role: filters.role ?? undefined }}
            >
                <Select value={filters.role ? String(filters.role) : ALL} onValueChange={filterByRole}>
                    <SelectTrigger className="w-48" aria-label="Filter by role">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value={ALL}>All roles</SelectItem>
                        {roles.map((role) => (
                            <SelectItem key={role.id} value={String(role.id)}>
                                {role.name}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            </ListToolbar>
            <UsersTable users={users} roles={roles} />
            <ListPagination pagination={pagination} />
        </AppLayout>
    );
}
