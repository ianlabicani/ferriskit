import { Form, Link } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/email_verifications';
import { destroy as logout } from '@/routes/sessions';
import type { VerifyEmailProps } from '@/types/generated';

export default function VerifyEmail({ email }: VerifyEmailProps) {
    return (
        <AuthLayout
            title="Verify your email"
            description={`We sent a verification link to ${email}. Open it to continue.`}
        >
            <Form action={store()} className="flex flex-col gap-4">
                {({ processing }) => (
                    <Button type="submit" disabled={processing}>
                        Send a new link
                    </Button>
                )}
            </Form>
            <Button variant="link" asChild>
                <Link href={logout()} as="button">
                    Log out
                </Link>
            </Button>
        </AuthLayout>
    );
}
