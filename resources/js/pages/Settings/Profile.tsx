import { Form, usePage } from '@inertiajs/react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppLayout } from '@/layouts/app-layout';
import { store as resendVerification } from '@/routes/email_verifications';
import { update } from '@/routes/settings/profile';
import type { ProfileEditProps } from '@/types/generated';
import { AccountNav } from './partials/account-nav';
import { DeleteAccountDialog } from './partials/delete-account-dialog';

export default function Profile({ can }: ProfileEditProps) {
    const { name, email, emailVerified } = usePage().props.auth.user!;

    return (
        <AppLayout title="Profile">
            <AccountNav />
            <Form action={update()} options={{ preserveScroll: true }} className="flex max-w-md flex-col gap-4">
                {({ errors, processing, isDirty }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="name">Name</Label>
                            <Input id="name" name="name" defaultValue={name} autoComplete="name" required />
                            <InputError message={errors.name} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="email">Email</Label>
                            <Input
                                id="email"
                                name="email"
                                type="email"
                                defaultValue={email}
                                autoComplete="username"
                                required
                            />
                            <InputError message={errors.email} />
                        </div>
                        <Button type="submit" className="self-start" disabled={processing || !isDirty}>
                            Save
                        </Button>
                    </>
                )}
            </Form>
            {!emailVerified && (
                <Form action={resendVerification()} className="flex max-w-md items-center gap-2 text-sm">
                    {({ processing }) => (
                        <>
                            <span className="text-muted-foreground">Your email is not verified.</span>
                            <Button type="submit" variant="link" className="px-0" disabled={processing}>
                                Send a new link
                            </Button>
                        </>
                    )}
                </Form>
            )}
            {can.delete && <DeleteAccountDialog />}
        </AppLayout>
    );
}
