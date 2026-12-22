import { Form } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { InputError } from '@/components/input-error';
import { PasswordInput } from '@/components/password-input';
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
import { destroy } from '@/routes/settings/profile';

/** Closes the account after the current password. A refusal (`roles`, `user`) shows in the dialog. */
export function DeleteAccountDialog() {
    return (
        <Dialog>
            <DialogTrigger asChild>
                <Button variant="destructive" className="self-start">
                    Delete account
                </Button>
            </DialogTrigger>
            <DialogContent>
                <Form action={destroy()} resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <DialogHeader>
                                <DialogTitle>Delete your account?</DialogTitle>
                                <DialogDescription>
                                    This removes your account for good. Enter your password to confirm.
                                </DialogDescription>
                            </DialogHeader>
                            <FormField id="delete-password" name="password" label="Password" error={errors.password}>
                                {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                            </FormField>
                            <InputError message={errors.roles ?? errors.user} />
                            <DialogFooter>
                                <DialogClose asChild>
                                    <Button variant="outline">Cancel</Button>
                                </DialogClose>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    Delete account
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
