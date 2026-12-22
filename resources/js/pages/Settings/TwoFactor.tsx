import { Form, Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { useFlashed } from '@/hooks/use-flashed';
import { edit, store } from '@/routes/settings/two_factor';
import { store as replaceRecoveryCodes } from '@/routes/settings/recovery_codes';
import type { NewRecoveryCodes, TwoFactorEditProps } from '@/types/generated';
import { RecoveryCodes } from './partials/recovery-codes';
import { TurnOffTwoFactorDialog } from './partials/turn-off-two-factor-dialog';
import { TwoFactorSetupForm } from './partials/two-factor-setup-form';

export default function TwoFactor({ enabled, recoveryCodesLeft, setup }: TwoFactorEditProps) {
    const [newCodes, dismiss] = useFlashed<NewRecoveryCodes>('newRecoveryCodes');

    return (
        <div className="flex flex-col gap-6">
            <Head title="Two-factor authentication" />
            <Heading
                variant="small"
                title="Two-factor authentication"
                description="After your password, signing in asks for a code from an app on your phone."
            />
            {setup && <TwoFactorSetupForm setup={setup} />}
            {!setup && !enabled && (
                <Form action={store()} options={{ preserveScroll: true }}>
                    {({ errors, processing }) => (
                        <>
                            <Button type="submit" disabled={processing}>
                                Set up two-factor
                            </Button>
                            <InputError message={errors.two_factor} />
                        </>
                    )}
                </Form>
            )}
            {enabled && (
                <>
                    {newCodes ? (
                        <RecoveryCodes codes={newCodes.codes} onDone={dismiss} />
                    ) : (
                        <div className="flex flex-col items-start gap-3">
                            <p className="text-sm">
                                Two-factor is on. You have {recoveryCodesLeft} recovery{' '}
                                {recoveryCodesLeft === 1 ? 'code' : 'codes'} left, for when you can’t use your app.
                            </p>
                            <Form action={replaceRecoveryCodes()} options={{ preserveScroll: true }}>
                                {({ processing }) => (
                                    <Button type="submit" variant="outline" disabled={processing}>
                                        Get new recovery codes
                                    </Button>
                                )}
                            </Form>
                            <p className="text-sm text-muted-foreground">New codes replace the ones you have.</p>
                        </div>
                    )}
                    <TurnOffTwoFactorDialog />
                </>
            )}
        </div>
    );
}

TwoFactor.layout = {
    breadcrumbs: [{ title: 'Two-factor', href: edit() }],
};
