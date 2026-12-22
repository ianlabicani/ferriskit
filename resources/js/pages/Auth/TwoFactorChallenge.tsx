import { Form } from '@inertiajs/react';
import { useState } from 'react';
import { CODE_LENGTH, CodeField } from '@/components/code-field';
import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';
import { store } from '@/routes/two_factor_challenges';

export default function TwoFactorChallenge() {
    const [recovering, setRecovering] = useState(false);
    const [code, setCode] = useState('');

    function switchMethod(clearErrors: () => void): void {
        clearErrors();
        setCode('');
        setRecovering(!recovering);
    }

    return (
        <AuthLayout
            title={recovering ? 'Use a recovery code' : 'Enter your code'}
            description={
                recovering
                    ? 'Enter one of the recovery codes you saved. Each works once.'
                    : 'Open your authenticator app and enter the code it shows.'
            }
        >
            <Form action={store()} onError={() => setCode('')} className="flex flex-col gap-4">
                {({ errors, processing, clearErrors }) => (
                    <>
                        {recovering ? (
                            <FormField name="recovery_code" label="Recovery code" error={errors.recovery_code}>
                                {(control) => (
                                    <Input
                                        {...control}
                                        type="text"
                                        autoComplete="off"
                                        autoCapitalize="none"
                                        spellCheck={false}
                                        required
                                        autoFocus
                                    />
                                )}
                            </FormField>
                        ) : (
                            <CodeField value={code} onChange={setCode} error={errors.code} autoFocus />
                        )}
                        <Button type="submit" disabled={processing || (!recovering && code.length < CODE_LENGTH)}>
                            Log in
                        </Button>
                        <Button type="button" variant="link" onClick={() => switchMethod(clearErrors)}>
                            {recovering ? 'Use your authenticator app' : 'Use a recovery code'}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
