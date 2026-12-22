import { REGEXP_ONLY_DIGITS } from 'input-otp';
import { InputError } from '@/components/input-error';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { Label } from '@/components/ui/label';

export const CODE_LENGTH = 6;

/** The six digits an authenticator app shows, sent as `code`. */
export function CodeField({
    value,
    onChange,
    error,
    autoFocus,
}: {
    value: string;
    onChange: (value: string) => void;
    error: string | undefined;
    autoFocus?: boolean;
}) {
    return (
        <div className="grid gap-2">
            <Label htmlFor="code">Code from your app</Label>
            <InputOTP
                id="code"
                name="code"
                value={value}
                onChange={onChange}
                maxLength={CODE_LENGTH}
                pattern={REGEXP_ONLY_DIGITS}
                inputMode="numeric"
                autoComplete="one-time-code"
                spellCheck={false}
                autoFocus={autoFocus}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? 'code-error' : undefined}
            >
                <InputOTPGroup>
                    {Array.from({ length: CODE_LENGTH }, (_, index) => (
                        <InputOTPSlot key={index} index={index} />
                    ))}
                </InputOTPGroup>
            </InputOTP>
            <InputError id="code-error" message={error} />
        </div>
    );
}
