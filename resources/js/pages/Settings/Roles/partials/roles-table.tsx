import { Link } from '@inertiajs/react';
import { KeyRound, Pencil } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { DeleteDialog } from '@/components/delete-dialog';
import { NameDialog } from '@/components/name-dialog';
import { destroy, update } from '@/routes/settings/roles';
import { edit as editPermissions } from '@/routes/settings/roles/permissions';
import type { RoleAbilities, RoleRow } from '@/types/generated';

export function RolesTable({ roles, can }: { roles: RoleRow[]; can: RoleAbilities }) {
    return (
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>Role</TableHead>
                    <TableHead>Permissions</TableHead>
                    <TableHead>Users</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {roles.map((role) => (
                    <TableRow key={role.id}>
                        <TableCell className="font-medium">
                            {role.name} {role.isProtected && <Badge variant="secondary">Protected</Badge>}
                        </TableCell>
                        <TableCell>{role.permissionsCount}</TableCell>
                        <TableCell>{role.usersCount}</TableCell>
                        <TableCell className="flex justify-end gap-1">
                            {can.assignPermissions && (
                                <Button variant="ghost" size="icon" asChild>
                                    <Link
                                        href={editPermissions({ role: role.id })}
                                        aria-label={`Permissions of ${role.name}`}
                                    >
                                        <KeyRound />
                                    </Link>
                                </Button>
                            )}
                            {can.update && !role.isProtected && (
                                <NameDialog
                                    action={update({ role: role.id })}
                                    title="Rename role"
                                    description="Give the role a new name."
                                    name={role.name}
                                    trigger={
                                        <Button variant="ghost" size="icon" aria-label={`Rename ${role.name}`}>
                                            <Pencil />
                                        </Button>
                                    }
                                />
                            )}
                            {can.delete && !role.isProtected && (
                                <DeleteDialog
                                    action={destroy({ role: role.id })}
                                    title="Delete role?"
                                    description={`“${role.name}” will be deleted. Only a role no user holds can be deleted.`}
                                    field="role"
                                    label={`Delete ${role.name}`}
                                />
                            )}
                        </TableCell>
                    </TableRow>
                ))}
                {roles.length === 0 && (
                    <TableRow>
                        <TableCell colSpan={4} className="text-center text-muted-foreground">
                            No roles found.
                        </TableCell>
                    </TableRow>
                )}
            </TableBody>
        </Table>
    );
}
