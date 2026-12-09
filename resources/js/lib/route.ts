/** An HTTP method Inertia can send. */
export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

/** A URL with its method; Inertia's `Link`, `router`, and `useForm` accept it as `href`. */
export type RouteDefinition = { url: string; method: Method };

export type RouteParam = string | number;

export type RouteOptions = {
    query?: Record<string, string | number | boolean | null | undefined>;
};

/**
 * Fill a route's URI pattern (`/roles/{role}`, `/archive/{year?}`, `/files/{*path}`) with its
 * parameters, and append the query string. Generated helpers in `resources/js/routes/` call it.
 */
export function url(
    pattern: string,
    params: Record<string, RouteParam | null | undefined>,
    options?: RouteOptions,
): string {
    const path = pattern.replace(
        /\/\{(\*?)(\w+)(\??)\}/g,
        (_segment, wildcard: string, name: string, optional: string) => {
            const value = params[name];
            if (value === null || value === undefined) {
                if (optional) {
                    return '';
                }
                throw new Error(`Missing route parameter "${name}" for ${pattern}`);
            }
            const text = String(value);

            return `/${wildcard ? text.split('/').map(encodeURIComponent).join('/') : encodeURIComponent(text)}`;
        },
    );

    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(options?.query ?? {})) {
        if (value !== null && value !== undefined && value !== '') {
            query.append(key, String(value));
        }
    }
    const search = query.toString();

    return `${path || '/'}${search ? `?${search}` : ''}`;
}

export function route(method: Method, url: string): RouteDefinition {
    return { method, url };
}
