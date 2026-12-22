import { Head, Link, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import Heading from '@/components/heading';
import { InputError } from '@/components/input-error';
import { UnsavedChanges } from '@/components/unsaved-changes';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableRow } from '@/components/ui/table';
import { index } from '@/routes/settings/roles';
import { edit, update } from '@/routes/settings/roles/permissions';
import type { RolePermissionsEditProps } from '@/types/generated';

export default function RolePermissions({ role, permissionIds, permissions }: RolePermissionsEditProps) {
    const form = useForm({ permissions: permissionIds });
    const locked = (isProtected: boolean) => role.isProtected && isProtected;

    const toggle = (id: string, checked: boolean) =>
        form.setData(
            'permissions',
            checked ? [...form.data.permissions, id] : form.data.permissions.filter((granted) => granted !== id),
        );

    return (
        <div className="flex flex-col gap-6">
            <Head title={`Permissions for ${role.name}`} />
            <Heading
                variant="small"
                title={`Permissions for ${role.name}`}
                description="Choose what anyone holding this role may do."
            />
            <Link href={index()} className="flex items-center gap-1 text-sm text-muted-foreground">
                <ArrowLeft className="size-4" /> Back to roles
            </Link>
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.submit(update({ role: role.id }), { preserveScroll: true });
                }}
                className="flex flex-col gap-4"
            >
                <UnsavedChanges when={form.isDirty && !form.processing} />
                <Table>
                    <TableBody>
                        {permissions.map((permission) => (
                            <TableRow key={permission.id}>
                                <TableCell className="flex items-center gap-2">
                                    <Checkbox
                                        id={`permission-${permission.id}`}
                                        checked={form.data.permissions.includes(permission.id)}
                                        disabled={locked(permission.isProtected)}
                                        onCheckedChange={(checked) => toggle(permission.id, checked === true)}
                                    />
                                    <Label
                                        htmlFor={`permission-${permission.id}`}
                                        className="peer-disabled:opacity-100"
                                    >
                                        {permission.name}
                                    </Label>
                                    {locked(permission.isProtected) && (
                                        <Badge variant="secondary">Always granted</Badge>
                                    )}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
                <InputError message={form.errors.permissions} />
                <Button type="submit" className="self-start" disabled={form.processing || !form.isDirty}>
                    Save permissions
                </Button>
            </form>
        </div>
    );
}

RolePermissions.layout = ({ role }: RolePermissionsEditProps) => ({
    breadcrumbs: [
        { title: 'Roles', href: index() },
        { title: role.name, href: edit({ role: role.id }) },
    ],
});
