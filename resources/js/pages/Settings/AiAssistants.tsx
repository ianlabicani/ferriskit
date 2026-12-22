import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { CopyButton } from '@/components/copy-button';
import Heading from '@/components/heading';
import { edit } from '@/routes/settings/ai_assistants';
import type { AiAssistantsEditProps } from '@/types/generated';
import { ConnectedApps } from './partials/connected-apps';

function Copyable({ text, label }: { text: string; label: string }) {
    return (
        <div className="flex items-center gap-2">
            <code className="bg-muted min-w-0 flex-1 rounded-md px-3 py-2 text-sm wrap-anywhere">{text}</code>
            <CopyButton text={text} label={label} />
        </div>
    );
}

function Step({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1">
            <h3 className="text-sm font-medium">{title}</h3>
            <div className="text-muted-foreground flex flex-col gap-2 text-sm">{children}</div>
        </div>
    );
}

export default function AiAssistants({ mcpUrl, publicMcpUrl, connectedApps }: AiAssistantsEditProps) {
    const { name } = usePage().props;
    const slug =
        name
            .toLowerCase()
            .match(/[a-z0-9]+/g)
            ?.join('-') ?? 'app';

    return (
        <>
            <Head title="AI assistants" />
            <div className="flex flex-col gap-6">
                <Heading
                    variant="small"
                    title="Connect your AI assistant"
                    description={`Let an assistant use ${name} for you. It acts as you, can do only what you can, and asks before a change that is hard to undo.`}
                />
                <Copyable text={mcpUrl} label="MCP address" />
                <Step title="Claude and ChatGPT">
                    <p>
                        Add a custom connector in the assistant’s settings and paste the address above. It sends you
                        here to sign in and approve.
                    </p>
                    <p>They connect from their own servers, so this works only at a public address.</p>
                </Step>
                <Step title="Claude Code">
                    <p>Run this, then type /mcp in Claude Code to sign in.</p>
                    <Copyable text={`claude mcp add --transport http ${slug} ${mcpUrl}`} label="Claude Code command" />
                </Step>
                <Step title="Anything else">
                    <p>An assistant that cannot sign in here can send an API token as its bearer token.</p>
                </Step>
            </div>
            <ConnectedApps apps={connectedApps} />
            <div className="flex flex-col gap-6">
                <Heading
                    variant="small"
                    title="For anyone without an account"
                    description={`This address answers questions about ${name} without signing in. It cannot see or change anyone’s account.`}
                />
                <Copyable text={publicMcpUrl} label="public MCP address" />
            </div>
        </>
    );
}

AiAssistants.layout = {
    breadcrumbs: [{ title: 'AI assistants', href: edit() }],
};
