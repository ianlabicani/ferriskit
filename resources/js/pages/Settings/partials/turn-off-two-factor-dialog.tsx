import { Form } from '@inertiajs/react';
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
import { destroy } from '@/routes/settings/two_factor';

export function TurnOffTwoFactorDialog() {
    return (
        <Dialog>
            <DialogTrigger asChild>
                <Button variant="destructive" className="self-start">
                    Turn off two-factor
                </Button>
            </DialogTrigger>
            <DialogContent>
                <Form action={destroy()} className="flex flex-col gap-4">
                    {({ processing }) => (
                        <>
                            <DialogHeader>
                                <DialogTitle>Turn off two-factor?</DialogTitle>
                                <DialogDescription>
                                    Your password alone will sign you in, and your recovery codes stop working.
                                </DialogDescription>
                            </DialogHeader>
                            <DialogFooter>
                                <DialogClose asChild>
                                    <Button variant="outline">Cancel</Button>
                                </DialogClose>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    Turn off
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
