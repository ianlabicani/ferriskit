import { ListPagination } from '@/components/list-pagination';
import { ListToolbar } from '@/components/list-toolbar';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { index, store } from '@/routes/settings/roles';
import type { RoleIndexProps } from '@/types/generated';
import { RoleNameDialog } from './partials/role-name-dialog';
import { RolesTable } from './partials/roles-table';

export default function RolesIndex({ roles, pagination, filters, can }: RoleIndexProps) {
    return (
        <AppLayout title="Roles">
            <ListToolbar route={index} search={filters.search} placeholder="Search roles">
                {can.create && (
                    <RoleNameDialog
                        action={store()}
                        title="Create role"
                        description="Name the role; give it permissions afterwards."
                        trigger={<Button className="ml-auto">Create role</Button>}
                    />
                )}
            </ListToolbar>
            <RolesTable roles={roles} can={can} />
            <ListPagination pagination={pagination} />
        </AppLayout>
    );
}
