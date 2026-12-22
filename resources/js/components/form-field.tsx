import type { ReactNode } from 'react';
import { InputError } from '@/components/input-error';
import { Label } from '@/components/ui/label';
import { cn } from '@/lib/utils';

/** What ties a control to its label, hint, and error; spread it on the control. */
export type FormFieldControl = {
    id: string;
    name: string;
    'aria-invalid': boolean;
    'aria-describedby': string | undefined;
};

type Props = {
    /** The field's name in the submitted form. */
    name: string;
    label: string;
    error: string | undefined;
    /** Help the user needs before they answer, such as a format. */
    hint?: string;
    /** The control's id, when the page has two fields with the same name. */
    id?: string;
    /** Keeps the label for screen readers only, where the page already says what to type. */
    labelHidden?: boolean;
    /** Sits at the end of the label's line, such as a "Forgot your password?" link. */
    labelAside?: ReactNode;
    className?: string;
    children: (control: FormFieldControl) => ReactNode;
};

/**
 * One labelled control with its hint and error. Screen readers announce the hint and the error
 * with the control, and a failed submit moves focus to the first field marked invalid.
 */
export function FormField({
    name,
    label,
    error,
    hint,
    id = name,
    labelHidden = false,
    labelAside,
    className,
    children,
}: Props) {
    const hintId = hint ? `${id}-hint` : undefined;
    const errorId = error ? `${id}-error` : undefined;

    return (
        <div className={cn('grid gap-2', className)}>
            <div className={cn('flex items-center justify-between gap-2', labelHidden && 'sr-only')}>
                <Label htmlFor={id}>{label}</Label>
                {labelAside}
            </div>
            {children({
                id,
                name,
                'aria-invalid': Boolean(error),
                'aria-describedby': [hintId, errorId].filter(Boolean).join(' ') || undefined,
            })}
            {hint && (
                <p id={hintId} className="text-muted-foreground text-sm">
                    {hint}
                </p>
            )}
            <InputError id={errorId} message={error} />
        </div>
    );
}
