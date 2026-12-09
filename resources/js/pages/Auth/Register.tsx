import { Form, Link } from '@inertiajs/react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/registrations';
import { create as login } from '@/routes/sessions';

export default function Register() {
    return (
        <AuthLayout title="Create an account" description="Enter your details to sign up.">
            <Form action={store()} resetOnError={['password', 'password_confirmation']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="name">Name</Label>
                            <Input id="name" name="name" autoComplete="name" required autoFocus />
                            <InputError message={errors.name} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="email">Email</Label>
                            <Input id="email" name="email" type="email" autoComplete="email" required />
                            <InputError message={errors.email} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="password">Password</Label>
                            <Input id="password" name="password" type="password" autoComplete="new-password" required />
                            <InputError message={errors.password} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="password_confirmation">Confirm password</Label>
                            <Input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                        </div>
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
