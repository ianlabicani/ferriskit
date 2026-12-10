import { Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { NameDialog } from '@/components/name-dialog';
import { Button } from '@/components/ui/button';
import { index, store } from '@/routes/settings/permissions';
import type { PermissionIndexProps } from '@/types/generated';
import { PermissionsTable } from './partials/permissions-table';

export default function PermissionsIndex({ permissions, pagination, filters, can }: PermissionIndexProps) {
    return (
        <div className="flex flex-col gap-6">
            <Head title="Permissions" />
            <Heading variant="small" title="Permissions" description="What a role can be allowed to do." />
            <ListToolbar route={index} search={filters.search} placeholder="Search permissions">
                {can.create && (
                    <NameDialog
                        action={store()}
                        title="Create permission"
                        description="Name the permission, such as “publish posts”."
                        trigger={<Button className="ml-auto">Create permission</Button>}
                    />
                )}
            </ListToolbar>
            <PermissionsTable permissions={permissions} can={can} />
            <ListPagination pagination={pagination} />
        </div>
    );
}

PermissionsIndex.layout = {
    breadcrumbs: [{ title: 'Permissions', href: index() }],
};
