import { DeleteDialog } from '@/components/delete-dialog';
import Heading from '@/components/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { relativeTime } from '@/lib/relative-time';
import { destroy } from '@/routes/settings/connected_apps';
import type { ConnectedAppRow } from '@/types/generated';

export function ConnectedApps({ apps }: { apps: ConnectedAppRow[] }) {
    return (
        <div className="flex flex-col gap-6">
            <Heading variant="small" title="Connected apps" description="Apps you allowed to act as you." />
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>App</TableHead>
                        <TableHead>Approved</TableHead>
                        <TableHead>Last used</TableHead>
                        <TableHead className="text-right">Actions</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {apps.map((app) => (
                        <TableRow key={app.id}>
                            <TableCell className="font-medium">{app.name}</TableCell>
                            <TableCell>{relativeTime(app.approvedAt)}</TableCell>
                            <TableCell>{app.lastUsedAt ? relativeTime(app.lastUsedAt) : 'Never'}</TableCell>
                            <TableCell className="flex justify-end">
                                <DeleteDialog
                                    action={destroy({ client: app.id })}
                                    title="Disconnect app?"
                                    description={`“${app.name}” stops working with your account immediately.`}
                                    field="client"
                                    label={`Disconnect ${app.name}`}
                                    confirm="Disconnect"
                                />
                            </TableCell>
                        </TableRow>
                    ))}
                    {apps.length === 0 && (
                        <TableRow>
                            <TableCell colSpan={4} className="text-center text-muted-foreground">
                                You haven’t connected any apps.
                            </TableCell>
                        </TableRow>
                    )}
                </TableBody>
            </Table>
        </div>
    );
}
