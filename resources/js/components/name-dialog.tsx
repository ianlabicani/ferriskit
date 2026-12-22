import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { FormField } from '@/components/form-field';
import { UnsavedChanges } from '@/components/unsaved-changes';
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
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import type { RouteDefinition } from '@/lib/route';

/** Creates a named record, or renames one: the same form with a different action and starting name. */
export function NameDialog({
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
    const { onOpenChange, track } = useUnsavedChanges(setOpen);

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent>
                <Form action={action} onSuccess={() => setOpen(false)} resetOnSuccess className="flex flex-col gap-4">
                    {({ errors, processing, isDirty }) => (
                        <>
                            <UnsavedChanges when={isDirty && !processing} onChange={track} />
                            <DialogHeader>
                                <DialogTitle>{title}</DialogTitle>
                                <DialogDescription>{description}</DialogDescription>
                            </DialogHeader>
                            <FormField name="name" label="Name" error={errors.name}>
                                {(control) => <Input {...control} defaultValue={name} required autoFocus />}
                            </FormField>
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
