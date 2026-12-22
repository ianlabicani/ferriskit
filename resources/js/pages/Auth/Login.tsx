import { Form, Link } from '@inertiajs/react';
import { FormField } from '@/components/form-field';
import { PasskeyButton } from '@/components/passkey-button';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';
import { create as forgotPassword } from '@/routes/password_resets';
import { create as startPasskey, store as finishPasskey } from '@/routes/passkey_sessions';
import { create as register } from '@/routes/registrations';
import { store } from '@/routes/sessions';

export default function Login() {
    return (
        <AuthLayout title="Log in" description="Enter your email and password to log in.">
            <Form action={store()} resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField name="email" label="Email" error={errors.email}>
                            {(control) => <Input {...control} type="email" autoComplete="email" required autoFocus />}
                        </FormField>
                        <FormField
                            name="password"
                            label="Password"
                            error={errors.password}
                            labelAside={
                                <Link href={forgotPassword()} className="text-sm underline">
                                    Forgot password?
                                </Link>
                            }
                        >
                            {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                        </FormField>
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
            <PasskeyButton start={startPasskey()} finish={finishPasskey()} label="Log in with a passkey" />
            <p className="text-center text-sm text-muted-foreground">
                No account yet?{' '}
                <Link href={register()} className="underline">
                    Sign up
                </Link>
            </p>
        </AuthLayout>
    );
}
