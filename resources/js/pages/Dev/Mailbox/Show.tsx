import { Head, Link } from '@inertiajs/react';
import { relativeTime } from '@/lib/relative-time';
import { index } from '@/routes/mailbox';
import type { MailboxShowProps } from '@/types/generated';

const URL_PATTERN = /(https?:\/\/[^\s<>"]+)/g;

/**
 * The plain-text body with its links clickable, which is what a reader of this page wants. Splitting
 * on a capturing pattern puts every link at an odd position.
 */
function TextBody({ text }: { text: string }) {
    return (
        <pre className="whitespace-pre-wrap break-words rounded-md border p-4 font-sans text-sm">
            {text.split(URL_PATTERN).map((part, position) =>
                position % 2 === 1 ? (
                    <a key={position} href={part} className="underline">
                        {part}
                    </a>
                ) : (
                    part
                ),
            )}
        </pre>
    );
}

/** One kept email: its links first, then the HTML as the recipient would see it. Local only. */
export default function Show({ message }: MailboxShowProps) {
    return (
        <main className="mx-auto flex max-w-3xl flex-col gap-4 p-6">
            <Head title={message.subject} />
            <Link href={index()} className="text-sm underline">
                Back to the mailbox
            </Link>
            <header>
                <h1 className="text-xl font-semibold">{message.subject}</h1>
                <p className="text-sm text-muted-foreground">
                    To {message.to}, <time dateTime={message.sentAt}>{relativeTime(message.sentAt)}</time>
                </p>
            </header>
            {message.text && <TextBody text={message.text} />}
            {message.html && (
                <iframe
                    title="HTML version"
                    srcDoc={message.html}
                    sandbox=""
                    className="h-[32rem] w-full rounded-md border bg-white"
                />
            )}
        </main>
    );
}
