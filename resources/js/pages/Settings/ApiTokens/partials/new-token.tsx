import { CopyButton } from '@/components/copy-button';
import { Button } from '@/components/ui/button';
import type { NewApiToken } from '@/types/generated';

export function NewToken({ token, onDone }: { token: NewApiToken; onDone: () => void }) {
    return (
        <div role="status" className="flex flex-col gap-3 rounded-lg border p-4">
            <p className="text-sm font-medium">Copy your new token for {token.name} now. You won't see it again.</p>
            <code className="block rounded bg-muted p-2 text-xs break-all">{token.secret}</code>
            <div className="flex flex-wrap items-center gap-2">
                <CopyButton text={token.secret} />
                <Button type="button" variant="ghost" onClick={onDone}>
                    Done
                </Button>
            </div>
        </div>
    );
}
