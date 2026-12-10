import { Head, router } from '@inertiajs/react';
import Heading from '@/components/heading';
import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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
        <div className="flex flex-col gap-6">
            <Head title="Users" />
            <Heading variant="small" title="Users" description="Give roles to the people who use the app." />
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
        </div>
    );
}

UsersIndex.layout = {
    breadcrumbs: [{ title: 'Users', href: index() }],
};
