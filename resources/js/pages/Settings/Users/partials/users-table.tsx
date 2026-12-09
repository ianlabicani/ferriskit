import { Badge } from '@/components/ui/badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { AssignableRole, UserRoleRow } from '@/types/generated';
import { EditUserRolesDialog } from './edit-user-roles-dialog';

export function UsersTable({ users, roles }: { users: UserRoleRow[]; roles: AssignableRole[] }) {
    const roleName = new Map(roles.map((role) => [role.id, role.name]));

    return (
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>User</TableHead>
                    <TableHead>Roles</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {users.map((user) => (
                    <TableRow key={user.id}>
                        <TableCell>
                            <div className="font-medium">{user.name}</div>
                            <div className="text-sm text-muted-foreground">{user.email}</div>
                        </TableCell>
                        <TableCell className="flex flex-wrap gap-1">
                            {user.roleIds.map((id) => (
                                <Badge key={id} variant="secondary">
                                    {roleName.get(id)}
                                </Badge>
                            ))}
                        </TableCell>
                        <TableCell className="text-right">
                            <EditUserRolesDialog user={user} roles={roles} />
                        </TableCell>
                    </TableRow>
                ))}
                {users.length === 0 && (
                    <TableRow>
                        <TableCell colSpan={3} className="text-center text-muted-foreground">
                            No users found.
                        </TableCell>
                    </TableRow>
                )}
            </TableBody>
        </Table>
    );
}
