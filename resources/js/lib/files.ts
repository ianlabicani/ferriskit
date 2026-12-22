/** A size a person reads, such as "2 MB", counting 1,024 bytes to a KB as Laravel's `max` rule does. */
export function formatBytes(bytes: number): string {
    if (bytes < 1024) {
        return `${bytes} bytes`;
    }

    const megabytes = bytes / 1024 / 1024;
    const [size, unit] = megabytes < 1 ? [bytes / 1024, 'KB'] : [megabytes, 'MB'];

    return `${Number(size.toFixed(1))} ${unit}`;
}

function acceptTokens(accept: string): string[] {
    return accept
        .split(',')
        .map((token) => token.trim().toLowerCase())
        .filter(Boolean);
}

/** Whether a file matches an `accept` list, which a browser applies to its picker but not to a drop. */
export function acceptsFile(file: File, accept: string | undefined): boolean {
    const tokens = acceptTokens(accept ?? '');
    const name = file.name.toLowerCase();
    const type = file.type.toLowerCase();

    return (
        tokens.length === 0 ||
        tokens.some((token) => {
            if (token.startsWith('.')) {
                return name.endsWith(token);
            }

            return token.endsWith('/*') ? type.startsWith(token.slice(0, -1)) : type === token;
        })
    );
}

/** An `accept` list in words: "image/png,.pdf" is "PNG or PDF". */
export function describeAccept(accept: string): string {
    const names = acceptTokens(accept).map((token) => {
        if (token.startsWith('.')) {
            return token.slice(1).toUpperCase();
        }

        const [group, subtype] = token.split('/');

        return subtype === '*' ? `any ${group}` : (subtype ?? '').toUpperCase();
    });

    return [...new Set(names)].join(' or ');
}
