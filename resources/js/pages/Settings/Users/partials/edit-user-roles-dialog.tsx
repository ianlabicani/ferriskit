import { useForm } from '@inertiajs/react';
import { UserCog } from 'lucide-react';
import { useState } from 'react';
import { InputError } from '@/components/input-error';
import { UnsavedChanges } from '@/components/unsaved-changes';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { update } from '@/routes/settings/users/roles';
import type { AssignableRole, UserRoleRow } from '@/types/generated';

export function EditUserRolesDialog({ user, roles }: { user: UserRoleRow; roles: AssignableRole[] }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ roles: user.roleIds });

    const toggle = (id: string, checked: boolean) =>
        form.setData('roles', checked ? [...form.data.roles, id] : form.data.roles.filter((held) => held !== id));

    const { onOpenChange, track } = useUnsavedChanges((next) => {
        setOpen(next);
        if (!next) {
            form.reset();
            form.clearErrors();
        }
    });

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={`Roles for ${user.name}`}>
                    <UserCog />
                </Button>
            </DialogTrigger>
            <DialogContent>
                <form
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.submit(update({ user: user.id }), {
                            preserveScroll: true,
                            onSuccess: () => setOpen(false),
                        });
                    }}
                    className="flex flex-col gap-4"
                >
                    <UnsavedChanges when={form.isDirty && !form.processing} onChange={track} />
                    <DialogHeader>
                        <DialogTitle>Roles for {user.name}</DialogTitle>
                        <DialogDescription>{user.email}</DialogDescription>
                    </DialogHeader>
                    <div className="flex flex-col gap-2">
                        {roles.map((role) => (
                            <div key={role.id} className="flex items-center gap-2">
                                <Checkbox
                                    id={`role-${user.id}-${role.id}`}
                                    checked={form.data.roles.includes(role.id)}
                                    onCheckedChange={(checked) => toggle(role.id, checked === true)}
                                />
                                <Label htmlFor={`role-${user.id}-${role.id}`}>{role.name}</Label>
                            </div>
                        ))}
                    </div>
                    <InputError message={form.errors.roles} />
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing || !form.isDirty}>
                            Save roles
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
