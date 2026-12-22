import { Form } from '@inertiajs/react';
import { Trash2 } from 'lucide-react';
import { useState } from 'react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import type { RouteDefinition } from '@/lib/route';

/**
 * Confirms a delete. A refused delete comes back as an error on `field` (the domain error's field),
 * shown in the dialog.
 */
export function DeleteDialog({
    action,
    title,
    description,
    field,
    label,
    confirm = 'Delete',
    onDeleted,
}: {
    action: RouteDefinition;
    title: string;
    description: string;
    field: string;
    label: string;
    /** The confirming button's word, when deleting reads as something else. */
    confirm?: string;
    onDeleted?: () => void;
}) {
    const [open, setOpen] = useState(false);

    function closeDeleted(): void {
        setOpen(false);
        onDeleted?.();
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={label}>
                    <Trash2 />
                </Button>
            </DialogTrigger>
            <DialogContent>
                <Form action={action} onSuccess={closeDeleted} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <DialogHeader>
                                <DialogTitle>{title}</DialogTitle>
                                <DialogDescription>{description}</DialogDescription>
                            </DialogHeader>
                            <InputError message={errors[field]} />
                            <DialogFooter>
                                <DialogClose asChild>
                                    <Button variant="outline">Cancel</Button>
                                </DialogClose>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    {confirm}
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
