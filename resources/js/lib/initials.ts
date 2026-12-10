/** One or two capital letters for an avatar: the first and last names' first letters. */
export function initials(fullName: string): string {
    const names = fullName.trim().split(/\s+/u).filter(Boolean);
    const first = (name: string | undefined): string => Array.from(name ?? '')[0] ?? '';

    if (names.length <= 1) {
        return first(names[0]).toUpperCase();
    }

    return `${first(names[0])}${first(names.at(-1))}`.toUpperCase();
}
