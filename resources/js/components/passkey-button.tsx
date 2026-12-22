import { router } from '@inertiajs/react';
import { Fingerprint } from 'lucide-react';
import { useState } from 'react';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { usePasskeySupport } from '@/hooks/use-passkey-support';
import { explainPasskeyError, provePasskey } from '@/lib/passkeys';
import type { RouteDefinition } from '@/lib/route';

type Props = {
    /** Where the browser learns what to ask the device for. */
    start: RouteDefinition;
    /** Where the device's answer goes. */
    finish: RouteDefinition;
    label: string;
};

/** Proves who is there with a passkey. Hidden where the browser has none to offer. */
export function PasskeyButton({ start, finish, label }: Props) {
    const supported = usePasskeySupport();
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);

    async function prove(): Promise<void> {
        setBusy(true);
        setError(null);
        try {
            const answer = await provePasskey(start);
            router.visit(finish, {
                data: answer,
                // `visit` would otherwise mount the page anew, and lose the error with it.
                preserveState: true,
                onError: (errors) => setError(errors.passkey ?? 'Please try again.'),
                onFinish: () => setBusy(false),
            });
        } catch (failure) {
            setError(explainPasskeyError(failure));
            setBusy(false);
        }
    }

    if (!supported) {
        return null;
    }

    return (
        <div className="grid gap-2">
            <Button type="button" variant="outline" disabled={busy} onClick={() => void prove()}>
                <Fingerprint aria-hidden="true" />
                {label}
            </Button>
            <div role="alert">
                <InputError message={error ?? undefined} />
            </div>
        </div>
    );
}
