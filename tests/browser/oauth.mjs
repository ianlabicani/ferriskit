// What an AI assistant does to connect: it registers, then opens the page where the user approves.

import { createHash, randomBytes } from 'node:crypto';
import { URL_BASE } from './support.mjs';

export async function register(redirectUri, name = 'Test assistant') {
    const response = await fetch(`${URL_BASE}/oauth/register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ client_name: name, redirect_uris: [redirectUri] }),
    });
    const { client_id: id } = await response.json();
    return { id, redirectUri, verifier: randomBytes(32).toString('base64url') };
}

export function authorizeUrl(client) {
    const query = new URLSearchParams({
        response_type: 'code',
        client_id: client.id,
        redirect_uri: client.redirectUri,
        state: 'state 1',
        code_challenge: createHash('sha256').update(client.verifier).digest('base64url'),
        code_challenge_method: 'S256',
        resource: `${URL_BASE}/mcp`,
    });
    return `/oauth/authorize?${query}`;
}

export function exchange(client, code) {
    return fetch(`${URL_BASE}/oauth/token`, {
        method: 'POST',
        body: new URLSearchParams({
            grant_type: 'authorization_code',
            client_id: client.id,
            redirect_uri: client.redirectUri,
            code_verifier: client.verifier,
            code,
        }),
    });
}

export function callTool(accessToken, name) {
    return fetch(`${URL_BASE}/mcp`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${accessToken}` },
        body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name } }),
    });
}
