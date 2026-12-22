import type { RouteDefinition } from '@/lib/route';

type Started<Options> = { ceremony: string; options: Options };

/** What the server checks, sent with whatever else the form holds. */
export type PasskeyAnswer = { ceremony: string; credential: string };

/** False over plain HTTP, except on localhost, because browsers keep passkeys to secure pages. */
export function supportsPasskeys(): boolean {
    return typeof PublicKeyCredential !== 'undefined' && 'parseCreationOptionsFromJSON' in PublicKeyCredential;
}

/** Has the device make a new passkey. */
export async function makePasskey(start: RouteDefinition): Promise<PasskeyAnswer> {
    const { ceremony, options } = await begin<PublicKeyCredentialCreationOptionsJSON>(start);
    const publicKey = PublicKeyCredential.parseCreationOptionsFromJSON(options);

    return answer(ceremony, await navigator.credentials.create({ publicKey }));
}

/** Has the device prove a passkey it holds. */
export async function provePasskey(start: RouteDefinition): Promise<PasskeyAnswer> {
    const { ceremony, options } = await begin<PublicKeyCredentialRequestOptionsJSON>(start);
    const publicKey = PublicKeyCredential.parseRequestOptionsFromJSON(options);

    return answer(ceremony, await navigator.credentials.get({ publicKey }));
}

/** What to tell the user, or nothing when they closed the browser's own dialog. */
export function explainPasskeyError(error: unknown): string | null {
    const name = error instanceof Error ? error.name : '';

    if (name === 'NotAllowedError' || name === 'AbortError') {
        return null;
    }
    if (name === 'InvalidStateError') {
        return 'This device already has a passkey for your account.';
    }
    if (error instanceof ServerRefusal && error.status === 429) {
        return 'Too many tries. Wait a minute and try again.';
    }
    if (error instanceof ServerRefusal && error.status === 423) {
        return 'Reload the page to confirm your password again.';
    }
    if (error instanceof ServerRefusal && error.status === 422) {
        return 'You already have 20 passkeys. Remove one to add another.';
    }
    return 'Your browser could not use a passkey here. Please try again.';
}

export class ServerRefusal extends Error {
    readonly status: number;

    constructor(status: number) {
        super(`The server answered ${status}.`);
        this.status = status;
    }
}

async function begin<Options>(start: RouteDefinition): Promise<Started<Options>> {
    const response = await fetch(start.url, { headers: { Accept: 'application/json' } });

    if (!response.ok) {
        throw new ServerRefusal(response.status);
    }
    return (await response.json()) as Started<Options>;
}

function answer(ceremony: string, credential: Credential | null): PasskeyAnswer {
    if (!credential) {
        throw new Error('The browser returned no passkey.');
    }
    // Text, so the form encoding cannot turn a number or an empty list inside it into something else.
    return { ceremony, credential: JSON.stringify(credential) };
}
