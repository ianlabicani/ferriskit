import { Form, Link } from '@inertiajs/react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';
import { create as forgotPassword } from '@/routes/password_resets';
import { create as register } from '@/routes/registrations';
import { store } from '@/routes/sessions';

export default function Login() {
    return (
        <AuthLayout title="Log in" description="Enter your email and password to log in.">
            <Form action={store()} resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="email">Email</Label>
                            <Input id="email" name="email" type="email" autoComplete="email" required autoFocus />
                            <InputError message={errors.email} />
                        </div>
                        <div className="grid gap-2">
                            <div className="flex items-center justify-between">
                                <Label htmlFor="password">Password</Label>
                                <Link href={forgotPassword()} className="text-sm underline">
                                    Forgot password?
                                </Link>
                            </div>
                            <Input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                            />
                            <InputError message={errors.password} />
                        </div>
                        <div className="flex items-center gap-2">
                            <Checkbox id="remember" name="remember" value="1" />
                            <Label htmlFor="remember">Remember me</Label>
                        </div>
                        <Button type="submit" disabled={processing}>
                            Log in
                        </Button>
                    </>
                )}
            </Form>
            <p className="text-center text-sm text-muted-foreground">
                No account yet?{' '}
                <Link href={register()} className="underline">
                    Sign up
                </Link>
            </p>
        </AuthLayout>
    );
}
