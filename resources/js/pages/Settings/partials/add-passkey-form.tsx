import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { usePasskeySupport } from '@/hooks/use-passkey-support';
import { explainPasskeyError, makePasskey } from '@/lib/passkeys';
import { create, store } from '@/routes/settings/passkeys';

export function AddPasskeyForm() {
    const supported = usePasskeySupport();
    const [name, setName] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string>();

    async function add(event: FormEvent): Promise<void> {
        event.preventDefault();
        setBusy(true);
        setError(undefined);
        try {
            const answer = await makePasskey(create());
            router.visit(store(), {
                data: { name, ...answer },
                preserveScroll: true,
                onSuccess: () => setName(''),
                // `visit` would otherwise mount the page anew, and lose the error with it.
                preserveState: true,
                onError: (errors) => setError(errors.name ?? errors.passkey ?? 'Please try again.'),
                onFinish: () => setBusy(false),
            });
        } catch (failure) {
            setError(explainPasskeyError(failure) ?? undefined);
            setBusy(false);
        }
    }

    if (!supported) {
        return <p className="text-sm">This browser can’t use passkeys on this page.</p>;
    }

    return (
        <form onSubmit={(event) => void add(event)} className="flex max-w-md flex-col gap-4">
            <FormField name="name" label="Passkey name" hint="Such as the device you are on." error={error}>
                {(control) => (
                    <Input
                        {...control}
                        type="text"
                        value={name}
                        onChange={(event) => setName(event.target.value)}
                        autoComplete="off"
                        maxLength={255}
                        required
                    />
                )}
            </FormField>
            <Button type="submit" className="self-start" disabled={busy || name.trim() === ''}>
                Add passkey
            </Button>
        </form>
    );
}
