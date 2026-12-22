import { CopyButton } from '@/components/copy-button';
import { Button } from '@/components/ui/button';

export function RecoveryCodes({ codes, onDone }: { codes: string[]; onDone: () => void }) {
    return (
        <div role="status" className="flex flex-col gap-3 rounded-lg border p-4">
            <p className="text-sm font-medium">
                Save these recovery codes now. You won't see them again. If you lose your phone, each one signs you in
                once.
            </p>
            <ul className="grid gap-1 rounded bg-muted p-3 font-mono text-xs sm:grid-cols-2">
                {codes.map((code) => (
                    <li key={code}>{code}</li>
                ))}
            </ul>
            <div className="flex flex-wrap items-center gap-2">
                <CopyButton text={codes.join('\n')} />
                <Button type="button" variant="ghost" onClick={onDone}>
                    I saved them
                </Button>
            </div>
        </div>
    );
}
