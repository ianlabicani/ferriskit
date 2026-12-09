import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { RouteDefinition } from '@/lib/route';

/** Creates a role, or renames one: the same form with a different action and starting name. */
export function RoleNameDialog({
    action,
    title,
    description,
    name = '',
    trigger,
}: {
    action: RouteDefinition;
    title: string;
    description: string;
    name?: string;
    trigger: ReactNode;
}) {
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent>
                <Form action={action} onSuccess={() => setOpen(false)} resetOnSuccess className="flex flex-col gap-4">
                    {({ errors, processing, isDirty }) => (
                        <>
                            <DialogHeader>
                                <DialogTitle>{title}</DialogTitle>
                                <DialogDescription>{description}</DialogDescription>
                            </DialogHeader>
                            <div className="grid gap-2">
                                <Label htmlFor="role-name">Name</Label>
                                <Input id="role-name" name="name" defaultValue={name} required autoFocus />
                                <InputError message={errors.name} />
                            </div>
                            <DialogFooter>
                                <Button type="submit" disabled={processing || !isDirty}>
                                    Save
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
