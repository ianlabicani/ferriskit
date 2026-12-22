import { Form, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import type { RouteDefinition } from '@/lib/route';
import { destroy, store } from '@/routes/oauth/authorizations';
import type { AppAuthorizeProps, AppRequest } from '@/types/generated';

function Answer({
    action,
    request,
    variant,
    children,
}: {
    action: RouteDefinition;
    request: AppRequest;
    variant?: 'outline';
    children: string;
}) {
    return (
        <Form action={action} transform={() => ({ ...request })} className="flex-1">
            {({ processing }) => (
                <Button type="submit" variant={variant} disabled={processing} className="w-full">
                    {children}
                </Button>
            )}
        </Form>
    );
}

export default function Authorize({ appName, destination, request }: AppAuthorizeProps) {
    const user = usePage().props.auth.user;

    return (
        <AuthLayout
            title={`Connect ${appName}?`}
            description="Approve only an app you started connecting yourself. Its name is what it calls itself."
        >
            <div className="flex flex-col gap-6 text-sm wrap-anywhere">
                <ul className="text-muted-foreground flex list-disc flex-col gap-2 pl-5">
                    <li>
                        It will act as{' '}
                        <strong className="text-foreground font-medium">
                            {user?.name} ({user?.email})
                        </strong>{' '}
                        with the app’s AI tools: anything you can do with them, and nothing more.
                    </li>
                    <li>
                        You will go to <strong className="text-foreground font-medium">{destination}</strong> next.
                    </li>
                    <li>You can disconnect it at any time in Settings, under AI assistants.</li>
                </ul>
                <div className="flex gap-3">
                    <Answer action={destroy()} request={request} variant="outline">
                        Deny
                    </Answer>
                    <Answer action={store()} request={request}>
                        Approve
                    </Answer>
                </div>
            </div>
        </AuthLayout>
    );
}
