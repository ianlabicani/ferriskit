import { Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { NameDialog } from '@/components/name-dialog';
import { Button } from '@/components/ui/button';
import { index, store } from '@/routes/settings/roles';
import type { RoleIndexProps } from '@/types/generated';
import { RolesTable } from './partials/roles-table';

export default function RolesIndex({ roles, pagination, filters, can }: RoleIndexProps) {
    return (
        <div className="flex flex-col gap-6">
            <Head title="Roles" />
            <Heading
                variant="small"
                title="Roles"
                description="Group permissions into roles, then give roles to users."
            />
            <ListToolbar route={index} search={filters.search} placeholder="Search roles">
                {can.create && (
                    <NameDialog
                        action={store()}
                        title="Create role"
                        description="Name the role; give it permissions afterwards."
                        trigger={<Button className="ml-auto">Create role</Button>}
                    />
                )}
            </ListToolbar>
            <RolesTable roles={roles} can={can} />
            <ListPagination pagination={pagination} />
        </div>
    );
}

RolesIndex.layout = {
    breadcrumbs: [{ title: 'Roles', href: index() }],
};
