import { Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { ListPagination } from '@/components/list-pagination';
import { NameDialog } from '@/components/name-dialog';
import { Button } from '@/components/ui/button';
import { useFlashed } from '@/hooks/use-flashed';
import { index, store } from '@/routes/settings/api_tokens';
import type { ApiTokenIndexProps, NewApiToken } from '@/types/generated';
import { ApiTokensTable } from './partials/api-tokens-table';
import { NewToken } from './partials/new-token';

export default function ApiTokensIndex({ tokens, pagination }: ApiTokenIndexProps) {
    const [newToken, dismiss] = useFlashed<NewApiToken>('newApiToken');

    return (
        <div className="flex flex-col gap-6">
            <Head title="API tokens" />
            <Heading variant="small" title="API tokens" description="Let your scripts and tools use the API as you." />
            <NameDialog
                action={store()}
                title="Create API token"
                description="Name the script or device that will use it."
                trigger={<Button className="self-start">Create token</Button>}
            />
            {newToken && <NewToken token={newToken} onDone={dismiss} />}
            <ApiTokensTable tokens={tokens} onRevoked={(id) => id === newToken?.id && dismiss()} />
            <ListPagination pagination={pagination} />
        </div>
    );
}

ApiTokensIndex.layout = {
    breadcrumbs: [{ title: 'API tokens', href: index() }],
};
