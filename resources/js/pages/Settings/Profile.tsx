import { useState } from 'react';
import { Form, Head, usePage } from '@inertiajs/react';
import Heading from '@/components/heading';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { UnsavedChanges } from '@/components/unsaved-changes';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { store as resendVerification } from '@/routes/email_verifications';
import { edit, update } from '@/routes/settings/profile';
import type { ProfileEditProps } from '@/types/generated';
import { DeleteAccountDialog } from './partials/delete-account-dialog';

export default function Profile({ can }: ProfileEditProps) {
    const { name, email, emailVerified } = usePage().props.auth.user!;
    const [typedEmail, setTypedEmail] = useState(email);
    const emailChanged = typedEmail.trim().toLowerCase() !== email;

    return (
        <div className="flex flex-col gap-6">
            <Head title="Profile" />
            <Heading variant="small" title="Profile information" description="Update your name and email address." />
            <Form
                action={update()}
                options={{ preserveScroll: true }}
                resetOnError={['password']}
                setDefaultsOnSuccess
                className="flex max-w-md flex-col gap-4"
            >
                {({ errors, processing, isDirty }) => (
                    <>
                        <UnsavedChanges when={isDirty && !processing} />
                        <FormField name="name" label="Name" error={errors.name}>
                            {(control) => <Input {...control} defaultValue={name} autoComplete="name" required />}
                        </FormField>
                        <FormField name="email" label="Email" error={errors.email}>
                            {(control) => (
                                <Input
                                    {...control}
                                    type="email"
                                    defaultValue={email}
                                    onChange={(event) => setTypedEmail(event.target.value)}
                                    autoComplete="username"
                                    required
                                />
                            )}
                        </FormField>
                        {emailChanged && (
                            <FormField
                                name="password"
                                label="Current password"
                                hint="Needed to change your email."
                                error={errors.password}
                            >
                                {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                            </FormField>
                        )}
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
        </div>
    );
}

Profile.layout = {
    breadcrumbs: [{ title: 'Profile', href: edit() }],
};
