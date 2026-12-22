import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

export function AuthLayout({
    title,
    description,
    children,
}: {
    title: string;
    description: string;
    children: ReactNode;
}) {
    const { status } = usePage().props;

    return (
        <main className="flex min-h-svh items-center justify-center bg-muted p-6">
            <Head title={title} />
            <Card className="w-full max-w-sm">
                <CardHeader>
                    <CardTitle>
                        <h1>{title}</h1>
                    </CardTitle>
                    <CardDescription>{description}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    {status && (
                        <p role="status" className="text-sm font-medium text-success">
                            {status}
                        </p>
                    )}
                    {children}
                </CardContent>
            </Card>
        </main>
    );
}
