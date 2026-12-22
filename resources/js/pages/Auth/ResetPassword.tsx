import { Form, usePage } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';
import { update } from '@/routes/password_resets';
import type { ResetPasswordProps } from '@/types/generated';

export default function ResetPassword({ email }: ResetPasswordProps) {
    const token = decodeURIComponent(new URL(usePage().url, 'http://localhost').pathname.split('/').pop() ?? '');

    return (
        <AuthLayout
            title="Set a new password"
            description="This also removes your passkeys and API tokens and disconnects your apps, in case someone else added them."
        >
            <Form
                action={update()}
                transform={(data) => ({ ...data, token, email })}
                resetOnSuccess={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField name="email" label="Email" error={errors.email}>
                            {(control) => (
                                <Input {...control} type="email" autoComplete="username" value={email} readOnly />
                            )}
                        </FormField>
                        <FormField name="password" label="New password" error={errors.password}>
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required autoFocus />}
                        </FormField>
                        <FormField
                            name="password_confirmation"
                            label="Confirm password"
                            error={errors.password_confirmation}
                        >
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required />}
                        </FormField>
                        <Button type="submit" disabled={processing}>
                            Reset password
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
