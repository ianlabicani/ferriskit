import { DeleteDialog } from '@/components/delete-dialog';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { relativeTime } from '@/lib/relative-time';
import { destroy } from '@/routes/settings/api_tokens';
import type { ApiTokenRow } from '@/types/generated';

export function ApiTokensTable({ tokens, onRevoked }: { tokens: ApiTokenRow[]; onRevoked: (id: string) => void }) {
    return (
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>Token</TableHead>
                    <TableHead>Last used</TableHead>
                    <TableHead>Expires</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {tokens.map((token) => (
                    <TableRow key={token.id}>
                        <TableCell className="font-medium">{token.name}</TableCell>
                        <TableCell>{token.lastUsedAt ? relativeTime(token.lastUsedAt) : 'Never'}</TableCell>
                        <TableCell>{relativeTime(token.expiresAt)}</TableCell>
                        <TableCell className="flex justify-end">
                            <DeleteDialog
                                action={destroy({ token: token.id })}
                                title="Revoke token?"
                                description={`Anything using “${token.name}” stops working immediately.`}
                                field="token"
                                label={`Revoke ${token.name}`}
                                confirm="Revoke"
                                onDeleted={() => onRevoked(token.id)}
                            />
                        </TableCell>
                    </TableRow>
                ))}
                {tokens.length === 0 && (
                    <TableRow>
                        <TableCell colSpan={4} className="text-center text-muted-foreground">
                            No API tokens yet.
                        </TableCell>
                    </TableRow>
                )}
            </TableBody>
        </Table>
    );
}
