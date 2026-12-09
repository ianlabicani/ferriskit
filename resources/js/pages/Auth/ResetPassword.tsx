import { Form, usePage } from '@inertiajs/react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';
import { update } from '@/routes/password_resets';
import type { ResetPasswordProps } from '@/types/generated';

export default function ResetPassword({ email }: ResetPasswordProps) {
    const token = decodeURIComponent(new URL(usePage().url, 'http://localhost').pathname.split('/').pop() ?? '');

    return (
        <AuthLayout title="Set a new password" description="Choose a new password for your account.">
            <Form
                action={update()}
                transform={(data) => ({ ...data, token, email })}
                resetOnSuccess={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="email">Email</Label>
                            <Input id="email" type="email" autoComplete="username" value={email} readOnly />
                            <InputError message={errors.email} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="password">New password</Label>
                            <Input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                                autoFocus
                            />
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
                            Reset password
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
