import type { ComponentProps } from 'react';
import { cn } from '@/lib/utils';

export function InputError({ message, className, ...props }: ComponentProps<'p'> & { message?: string }) {
    if (!message) {
        return null;
    }

    return (
        <p role="alert" {...props} className={cn('text-sm text-destructive', className)}>
            {message}
        </p>
    );
}
