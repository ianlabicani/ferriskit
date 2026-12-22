// Credit: https://usehooks-ts.com/
import { useEffect, useRef, useState } from 'react';

export type CopiedValue = string | null;
export type CopyFn = (text: string) => Promise<boolean>;
export type UseClipboardReturn = [CopiedValue, CopyFn];

export function useClipboard(resetAfterMs = 2000): UseClipboardReturn {
    const [copiedText, setCopiedText] = useState<CopiedValue>(null);
    const timeoutRef = useRef<number | null>(null);

    useEffect(() => {
        return () => {
            if (timeoutRef.current !== null) {
                window.clearTimeout(timeoutRef.current);
            }
        };
    }, []);

    const copy: CopyFn = async (text) => {
        if (!navigator?.clipboard) {
            console.warn('Clipboard not supported');

            return false;
        }

        try {
            await navigator.clipboard.writeText(text);
            setCopiedText(text);

            if (timeoutRef.current !== null) {
                window.clearTimeout(timeoutRef.current);
            }

            if (resetAfterMs > 0) {
                timeoutRef.current = window.setTimeout(() => {
                    setCopiedText((current) => (current === text ? null : current));
                }, resetAfterMs);
            }

            return true;
        } catch (error) {
            console.warn('Copy failed', error);
            setCopiedText(null);

            return false;
        }
    };

    return [copiedText, copy];
}
