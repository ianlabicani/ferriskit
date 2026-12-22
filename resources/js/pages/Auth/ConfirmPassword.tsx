import { Form } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/password_confirmations';

export default function ConfirmPassword() {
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
        </AuthLayout>
    );
}
