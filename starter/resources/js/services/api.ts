import { reportBackendApiError } from '@/services/devErrors';

export class ApiError extends Error {
    public readonly status: number;
    public readonly payload: unknown;

    public constructor(status: number, message: string, payload?: unknown) {
        super(message);
        this.name = 'ApiError';
        this.status = status;
        this.payload = payload;
    }
}

function readXsrfToken(): string | null {
    if (typeof document === 'undefined') {
        return null;
    }

    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);

    return match ? decodeURIComponent(match[1]) : null;
}

export async function apiRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
    const headers = new Headers(init.headers);
    headers.set('Accept', 'application/json');

    const method = (init.method ?? 'GET').toUpperCase();
    if (method !== 'GET' && method !== 'HEAD') {
        if (!headers.has('Content-Type') && typeof init.body === 'string') {
            headers.set('Content-Type', 'application/json');
        }

        const xsrfToken = readXsrfToken();
        if (xsrfToken && !headers.has('X-XSRF-TOKEN')) {
            headers.set('X-XSRF-TOKEN', xsrfToken);
        }
    }

    const response = await fetch(path, {
        credentials: 'same-origin',
        ...init,
        headers,
    });

    if (import.meta.env.DEV && typeof window !== 'undefined' && !path.startsWith('/api/_taoh/debugbar')) {
        window.dispatchEvent(new Event('taoh:debugbar-refresh'));
    }

    const contentType = response.headers.get('content-type') ?? '';
    const isJson = contentType.includes('application/json');
    const body: unknown = isJson ? await response.json() : await response.text();

    if (!response.ok) {
        if (import.meta.env.DEV && response.status >= 500) {
            reportBackendApiError(response.status, method, path, body);
        }

        const message =
            typeof body === 'object' && body !== null && 'message' in body && typeof body.message === 'string'
                ? body.message
                : response.statusText || `Request failed with status ${response.status}`;

        throw new ApiError(response.status, message, body);
    }

    return body as T;
}
