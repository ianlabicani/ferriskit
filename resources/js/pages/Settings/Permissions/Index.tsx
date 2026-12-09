import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { NameDialog } from '@/components/name-dialog';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { index, store } from '@/routes/settings/permissions';
import type { PermissionIndexProps } from '@/types/generated';
import { PermissionsTable } from './partials/permissions-table';

export default function PermissionsIndex({ permissions, pagination, filters, can }: PermissionIndexProps) {
    return (
        <AppLayout title="Permissions">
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
        </AppLayout>
    );
}
