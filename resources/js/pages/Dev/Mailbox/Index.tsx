import { Head, Link } from '@inertiajs/react';
import { ListPagination } from '@/components/list-pagination';
import { relativeTime } from '@/lib/relative-time';
import { show } from '@/routes/mailbox';
import type { MailboxIndexProps } from '@/types/generated';

/** Every email the local `mailbox` mailer kept, newest first. Local only. */
export default function Index({ messages, pagination }: MailboxIndexProps) {
    return (
        <main className="mx-auto flex max-w-3xl flex-col gap-4 p-6">
            <Head title="Mailbox" />
            <header>
                <h1 className="text-xl font-semibold">Mailbox</h1>
                <p className="text-sm text-muted-foreground">
                    Emails this app would have sent. Only on your machine (APP_ENV=local, MAIL_MAILER=mailbox).
                </p>
            </header>
            {messages.length === 0 ? (
                <p className="text-sm text-muted-foreground">No email yet.</p>
            ) : (
                <ul className="divide-y rounded-md border">
                    {messages.map((message) => (
                        <li key={message.id}>
                            <Link
                                href={show({ mailbox_message: message.id })}
                                className="flex items-baseline justify-between gap-4 px-4 py-3 hover:bg-muted"
                            >
                                <span className="min-w-0">
                                    <span className="block truncate font-medium">{message.subject}</span>
                                    <span className="block truncate text-sm text-muted-foreground">{message.to}</span>
                                </span>
                                <time dateTime={message.sentAt} className="shrink-0 text-sm text-muted-foreground">
                                    {relativeTime(message.sentAt)}
                                </time>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
            <ListPagination pagination={pagination} />
        </main>
    );
}
