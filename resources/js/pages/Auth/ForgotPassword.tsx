import { Form, Link } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/password_resets';
import { create as login } from '@/routes/sessions';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Forgot your password?" description="Enter your email and we will send you a reset link.">
            <Form action={store()} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required autoFocus />}
                        </FormField>
                        <Button type="submit" disabled={processing}>
                            Email me a reset link
                        </Button>
                    </>
                )}
            </Form>
            <p className="text-center text-sm text-muted-foreground">
                <Link href={login()} className="underline">
                    Back to log in
                </Link>
            </p>
        </AuthLayout>
    );
}
