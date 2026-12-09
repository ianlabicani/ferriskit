import { Pencil } from 'lucide-react';
import { DeleteDialog } from '@/components/delete-dialog';
import { NameDialog } from '@/components/name-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { destroy, update } from '@/routes/settings/permissions';
import type { PermissionAbilities, PermissionRow } from '@/types/generated';

export function PermissionsTable({ permissions, can }: { permissions: PermissionRow[]; can: PermissionAbilities }) {
    return (
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>Permission</TableHead>
                    <TableHead>Roles</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {permissions.map((permission) => (
                    <TableRow key={permission.id}>
                        <TableCell className="font-medium">
                            {permission.name} {permission.isProtected && <Badge variant="secondary">Protected</Badge>}
                        </TableCell>
                        <TableCell>{permission.rolesCount}</TableCell>
                        <TableCell className="flex justify-end gap-1">
                            {can.update && !permission.isProtected && (
                                <NameDialog
                                    action={update({ permission: permission.id })}
                                    title="Rename permission"
                                    description="Give the permission a new name."
                                    name={permission.name}
                                    trigger={
                                        <Button variant="ghost" size="icon" aria-label={`Rename ${permission.name}`}>
                                            <Pencil />
                                        </Button>
                                    }
                                />
                            )}
                            {can.delete && !permission.isProtected && (
                                <DeleteDialog
                                    action={destroy({ permission: permission.id })}
                                    title="Delete permission?"
                                    description={`“${permission.name}” will be deleted. Only a permission no role grants can be deleted.`}
                                    field="permission"
                                    label={`Delete ${permission.name}`}
                                />
                            )}
                        </TableCell>
                    </TableRow>
                ))}
                {permissions.length === 0 && (
                    <TableRow>
                        <TableCell colSpan={3} className="text-center text-muted-foreground">
                            No permissions found.
                        </TableCell>
                    </TableRow>
                )}
            </TableBody>
        </Table>
    );
}
