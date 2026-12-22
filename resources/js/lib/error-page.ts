export type ErrorPageContent = {
    title: string;
    description: string;
    /** Whether loading the same page again could work. */
    canRetry: boolean;
};

const PAGES: Record<number, ErrorPageContent> = {
    401: { title: 'Log in to continue', description: 'This page needs you to be logged in.', canRetry: false },
    403: {
        title: 'You can’t open this page',
        description: 'Your account does not have access to it.',
        canRetry: false,
    },
    404: { title: 'Page not found', description: 'It may have moved, or the link may be wrong.', canRetry: false },
    419: { title: 'This page expired', description: 'Load it again, then retry what you were doing.', canRetry: true },
    429: { title: 'Too many requests', description: 'Wait a moment, then try again.', canRetry: true },
    500: {
        title: 'Something went wrong',
        description: 'The problem is on our side. Try again shortly.',
        canRetry: true,
    },
    503: { title: 'Down for maintenance', description: 'We will be back shortly.', canRetry: true },
};

/** What an error page says for a status. A status without its own words gets its class's. */
export function errorPageContent(status: number): ErrorPageContent {
    return (
        PAGES[status] ??
        (status >= 500
            ? PAGES[500]
            : { title: 'This request didn’t work', description: 'Go back and try again.', canRetry: false })
    );
}
