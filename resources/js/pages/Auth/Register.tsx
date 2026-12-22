import { Form, Link } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/registrations';
import { create as login } from '@/routes/sessions';

export default function Register() {
    return (
        <AuthLayout title="Create an account" description="Enter your details to sign up.">
            <Form action={store()} resetOnError={['password', 'password_confirmation']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField name="name" label="Name" error={errors.name}>
                            {(control) => <Input {...control} autoComplete="name" required autoFocus />}
                        </FormField>
                        <FormField name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required />}
                        </FormField>
                        <FormField name="password" label="Password" error={errors.password}>
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required />}
                        </FormField>
                        <FormField
                            name="password_confirmation"
                            label="Confirm password"
                            error={errors.password_confirmation}
                        >
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required />}
                        </FormField>
                        <Button type="submit" disabled={processing}>
                            Create account
                        </Button>
                    </>
                )}
            </Form>
            <p className="text-center text-sm text-muted-foreground">
                Already have an account?{' '}
                <Link href={login()} className="underline">
                    Log in
                </Link>
            </p>
        </AuthLayout>
    );
}
