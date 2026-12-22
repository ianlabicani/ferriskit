import { Form, router } from '@inertiajs/react';
import { useState } from 'react';
import { CODE_LENGTH, CodeField } from '@/components/code-field';
import { CopyButton } from '@/components/copy-button';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { destroy, update } from '@/routes/settings/two_factor';
import type { TwoFactorSetup } from '@/types/generated';

export function TwoFactorSetupForm({ setup }: { setup: TwoFactorSetup }) {
    const [code, setCode] = useState('');

    return (
        <div className="flex flex-col gap-6">
            <div className="flex flex-col gap-3">
                <p className="text-sm">
                    Scan this with an authenticator app, such as the one your password manager has.
                </p>
                <img
                    src={`data:image/svg+xml,${encodeURIComponent(setup.qrCode)}`}
                    alt="QR code with your setup key"
                    className="size-48 rounded-lg border"
                />
                <p className="text-sm text-muted-foreground">Can’t scan it? Enter this key in the app instead.</p>
                <div className="flex items-center gap-2">
                    <code className="min-w-0 rounded bg-muted p-2 text-xs break-all">{setup.key}</code>
                    <CopyButton text={setup.key} label="setup key" />
                </div>
            </div>
            <Form
                action={update()}
                options={{ preserveScroll: true }}
                onError={() => setCode('')}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <CodeField value={code} onChange={setCode} error={errors.code} />
                        <FormField
                            name="password"
                            label="Current password"
                            hint="Turning it on signs you out everywhere else, removes your passkeys and API tokens, and disconnects your apps."
                            error={errors.password}
                            className="max-w-md"
                        >
                            {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                        </FormField>
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" disabled={processing || code.length < CODE_LENGTH}>
                                Turn on two-factor
                            </Button>
                            <Button
                                type="button"
                                variant="ghost"
                                disabled={processing}
                                onClick={() => router.visit(destroy())}
                            >
                                Cancel setup
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}
