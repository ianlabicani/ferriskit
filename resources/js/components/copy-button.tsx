import { Check, Copy } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { useClipboard } from '@/hooks/use-clipboard';

type Props = {
    text: string;
    /** What is copied, for a row's icon-only button. Without it the button shows its own words. */
    label?: string;
};

export function CopyButton({ text, label }: Props) {
    const [copiedText, copy] = useClipboard();
    const copied = copiedText === text;
    const Icon = copied ? Check : Copy;
    const words = copied ? 'Copied' : 'Copy';

    async function copyText(): Promise<void> {
        if (!(await copy(text))) {
            toast.error('Your browser blocked copying. Allow it and try again.');
        }
    }

    return (
        <Button
            type="button"
            variant={label ? 'ghost' : 'outline'}
            size={label ? 'icon' : 'default'}
            title={label && `${words} ${label}`}
            aria-label={label && `${words} ${label}`}
            onClick={() => void copyText()}
        >
            <Icon aria-hidden="true" />
            {!label && words}
        </Button>
    );
}
