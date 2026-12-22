import { Form } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { PasskeyButton } from '@/components/passkey-button';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { create as startPasskey, store as finishPasskey } from '@/routes/passkey_confirmations';
import { store } from '@/routes/password_confirmations';
import type { ConfirmPasswordProps } from '@/types/generated';

export default function ConfirmPassword({ hasPasskeys }: ConfirmPasswordProps) {
    return (
        <AuthLayout
            title="Confirm your password"
            description="You are about to change how you sign in, so enter your password again."
        >
            <Form action={store()} resetOnError className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField name="password" label="Password" error={errors.password}>
                            {(control) => (
                                <PasswordInput {...control} autoComplete="current-password" required autoFocus />
                            )}
                        </FormField>
                        <Button type="submit" disabled={processing}>
                            Confirm
                        </Button>
                    </>
                )}
            </Form>
            {hasPasskeys && (
                <PasskeyButton start={startPasskey()} finish={finishPasskey()} label="Use a passkey instead" />
            )}
        </AuthLayout>
    );
}
