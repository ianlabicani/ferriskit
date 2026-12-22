import type { ComponentProps } from 'react';
import { cn } from '@/lib/utils';

/** Centres an app page's content with side margins that grow with the screen. */
export function PageContainer({ className, ...props }: ComponentProps<'div'>) {
    return (
        <div
            className={cn('mx-auto flex w-full max-w-7xl flex-col gap-6 px-4 py-4 sm:px-6 lg:px-8 lg:py-6', className)}
            {...props}
        />
    );
}
