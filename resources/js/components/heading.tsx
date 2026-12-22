/** The page's own heading, its `h1`; or, `small`, that of one part of it. */
export default function Heading({
    title,
    description,
    variant = 'default',
}: {
    title: string;
    description?: string;
    variant?: 'default' | 'small';
}) {
    const Level = variant === 'small' ? 'h2' : 'h1';

    return (
        <header className={variant === 'small' ? '' : 'mb-8 space-y-0.5'}>
            <Level
                className={
                    variant === 'small' ? 'mb-0.5 text-base font-medium' : 'text-xl font-semibold tracking-tight'
                }
            >
                {title}
            </Level>
            {description && <p className="text-muted-foreground text-sm">{description}</p>}
        </header>
    );
}
