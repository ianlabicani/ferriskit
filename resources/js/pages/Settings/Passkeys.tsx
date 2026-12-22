import { Head } from '@inertiajs/react';
import { DeleteDialog } from '@/components/delete-dialog';
import Heading from '@/components/heading';
import { relativeTime } from '@/lib/relative-time';
import { destroy, edit } from '@/routes/settings/passkeys';
import type { PasskeysEditProps } from '@/types/generated';
import { AddPasskeyForm } from './partials/add-passkey-form';

export default function Passkeys({ passkeys }: PasskeysEditProps) {
    return (
        <div className="flex flex-col gap-6">
            <Head title="Passkeys" />
            <Heading
                variant="small"
                title="Passkeys"
                description="Sign in with your fingerprint, face, or screen lock instead of your password and code."
            />
            {passkeys.length === 0 ? (
                <p className="text-sm text-muted-foreground">You haven’t added any passkeys.</p>
            ) : (
                <ul className="divide-y rounded-lg border">
                    {passkeys.map((passkey) => (
                        <li key={passkey.id} className="flex items-center justify-between gap-3 p-4">
                            <div className="min-w-0">
                                <p className="truncate text-sm font-medium">{passkey.name}</p>
                                <p className="text-sm text-muted-foreground">
                                    Added {relativeTime(passkey.createdAt)},{' '}
                                    {passkey.lastUsedAt
                                        ? `last used ${relativeTime(passkey.lastUsedAt)}`
                                        : 'never used'}
                                </p>
                            </div>
                            <DeleteDialog
                                action={destroy({ passkey: passkey.id })}
                                title={`Remove ${passkey.name}?`}
                                description="It will no longer sign you in here, and other browsers it signed in are signed out. Your device may still list it until you delete it there."
                                field="passkey"
                                label={`Remove ${passkey.name}`}
                                confirm="Remove"
                            />
                        </li>
                    ))}
                </ul>
            )}
            <AddPasskeyForm />
        </div>
    );
}

Passkeys.layout = {
    breadcrumbs: [{ title: 'Passkeys', href: edit() }],
};
