export interface DevSourceLine {
    number: number;
    code: string;
    current: boolean;
}

export interface DevSourceSnippet {
    title: string;
    file: string;
    line?: number;
    language: 'rust' | 'typescript' | 'text';
    lines: DevSourceLine[];
}

export interface DevSqlBinding {
    type_name: string;
    value?: string | null;
}

export interface DevSqlError {
    reason: string;
    sql: string;
    connection: string;
    driver: string;
    code?: string | null;
    constraint?: string | null;
    kind?: string | null;
    bindings: DevSqlBinding[];
    elapsed_us?: number | null;
    hint?: string | null;
}

export interface DevStackFrame {
    function?: string | null;
    file?: string | null;
    line?: number | null;
    column?: number | null;
    in_app: boolean;
    rawUrl?: string;
}

export interface DevErrorEntry {
    id: string;
    origin: 'backend-api' | 'react-render' | 'runtime';
    timestamp: string;
    title: string;
    message: string;
    status?: number;
    method?: string;
    url?: string;
    routeHandler?: string;
    file?: string;
    line?: number;
    column?: number;
    source?: DevSourceSnippet;
    template?: DevSourceSnippet;
    sql?: DevSqlError;
    causes: string[];
    frames: DevStackFrame[];
    componentStack?: string;
}

interface BackendDebugPayload {
    message?: string;
    status?: number;
    error?: string;
    method?: string;
    url?: string;
    file?: string;
    line?: number;
    causes?: unknown[];
    route?: { handler?: string; uri?: string };
    source?: {
        title?: string;
        file?: string;
        line?: number;
        language?: string;
        lines?: DevSourceLine[];
    };
    template?: {
        title?: string;
        file?: string;
        line?: number;
        language?: string;
        lines?: DevSourceLine[];
    };
    sql?: DevSqlError;
    frames?: DevStackFrame[];
}

type Listener = (entries: DevErrorEntry[]) => void;

let entries: DevErrorEntry[] = [];
const listeners = new Set<Listener>();
let nextId = 1;

function emit() {
    const snapshot = [...entries];
    for (const listener of listeners) {
        listener(snapshot);
    }
}

export function subscribeDevErrors(listener: Listener): () => void {
    listeners.add(listener);
    listener([...entries]);
    return () => {
        listeners.delete(listener);
    };
}

export function clearDevErrors(): void {
    entries = [];
    emit();
}

export function dismissDevError(id: string): void {
    entries = entries.filter((entry) => entry.id !== id);
    emit();
}

function pushEntry(entry: DevErrorEntry): void {
    entries = [entry, ...entries].slice(0, 15);
    emit();
}

function updateEntry(id: string, patch: Partial<DevErrorEntry>): void {
    entries = entries.map((entry) => (entry.id === id ? { ...entry, ...patch } : entry));
    emit();
}

function cleanDisplayPath(rawUrl: string): string {
    try {
        const parsed = new URL(rawUrl, window.location.origin);
        return parsed.pathname.replace(/^\/+/, '');
    } catch {
        return rawUrl.split('?')[0] ?? rawUrl;
    }
}

function isAppFrontendUrl(rawUrl: string): boolean {
    return (
        rawUrl.includes('/resources/js/') &&
        !rawUrl.includes('/node_modules/') &&
        !rawUrl.includes('/@vite/') &&
        !rawUrl.includes('/@react-refresh')
    );
}

export function parseJsStackFrames(stack?: string): DevStackFrame[] {
    if (!stack) {
        return [];
    }

    const frames: DevStackFrame[] = [];
    const lines = stack.split('\n');

    for (const rawLine of lines) {
        const trimmed = rawLine.trim();
        if (!trimmed) {
            continue;
        }

        // Chrome / V8: "at fnName (http://localhost:5173/resources/js/foo.tsx:12:5)" or "at http://...:12:5"
        const v8Match = /^at\s+(?:(.+?)\s+\()?((?:https?:\/\/|\/)[^)\s]+):(\d+):(\d+)\)?$/.exec(trimmed);
        if (v8Match) {
            const fnName = v8Match[1] ?? null;
            const rawUrl = v8Match[2] ?? '';
            const line = Number.parseInt(v8Match[3] ?? '0', 10) || null;
            const column = Number.parseInt(v8Match[4] ?? '0', 10) || null;
            frames.push({
                function: fnName,
                file: cleanDisplayPath(rawUrl),
                line,
                column,
                in_app: isAppFrontendUrl(rawUrl),
                rawUrl,
            });
            continue;
        }

        // Firefox / Safari: "fnName@http://localhost:5173/resources/js/foo.tsx:12:5"
        const ffMatch = /^(.*?)@((?:https?:\/\/|\/)[^\s]+):(\d+):(\d+)$/.exec(trimmed);
        if (ffMatch) {
            const fnName = ffMatch[1] || null;
            const rawUrl = ffMatch[2] ?? '';
            const line = Number.parseInt(ffMatch[3] ?? '0', 10) || null;
            const column = Number.parseInt(ffMatch[4] ?? '0', 10) || null;
            frames.push({
                function: fnName,
                file: cleanDisplayPath(rawUrl),
                line,
                column,
                in_app: isAppFrontendUrl(rawUrl),
                rawUrl,
            });
        }
    }

    return frames.slice(0, 25);
}

function buildSnippetLines(sourceText: string, focusLine: number): DevSourceLine[] {
    const allLines = sourceText.split(/\r?\n/);
    if (focusLine <= 0 || focusLine > allLines.length) {
        return [];
    }

    const first = Math.max(1, focusLine - 5);
    const last = Math.min(allLines.length, first + 14);
    const result: DevSourceLine[] = [];

    for (let num = first; num <= last; num += 1) {
        result.push({
            number: num,
            code: allLines[num - 1] ?? '',
            current: num === focusLine,
        });
    }

    return result;
}

export async function fetchFrontendSourceSnippet(
    rawUrl: string,
    line: number,
    title = 'Frontend Source',
): Promise<DevSourceSnippet | null> {
    if (!import.meta.env.DEV || !rawUrl || line <= 0) {
        return null;
    }

    try {
        const parsed = new URL(rawUrl, window.location.origin);
        if (!parsed.pathname.startsWith('/resources/js/')) {
            return null;
        }

        const rawRequestUrl = `${parsed.origin}${parsed.pathname}?raw`;
        const response = await fetch(rawRequestUrl, { credentials: 'omit' });
        if (!response.ok) {
            return null;
        }

        const moduleText = await response.text();
        let sourceText = moduleText;
        const prefix = 'export default ';
        if (moduleText.startsWith(prefix)) {
            const literal = moduleText.slice(prefix.length).trim().replace(/;$/, '');
            const parsedLiteral: unknown = JSON.parse(literal);
            if (typeof parsedLiteral === 'string') {
                sourceText = parsedLiteral;
            }
        }

        const lines = buildSnippetLines(sourceText, line);
        if (lines.length === 0) {
            return null;
        }

        return {
            title,
            file: parsed.pathname.replace(/^\/+/, ''),
            line,
            language: 'typescript',
            lines,
        };
    } catch {
        return null;
    }
}

export function reportBackendApiError(status: number, method: string, url: string, payload: unknown): void {
    if (!import.meta.env.DEV || status < 500) {
        return;
    }

    const data = (typeof payload === 'object' && payload !== null ? payload : {}) as BackendDebugPayload;
    const message =
        typeof data.message === 'string' && data.message.length > 0
            ? data.message
            : typeof payload === 'string' && payload.length > 0
              ? payload.slice(0, 400)
              : `Server error (${status})`;

    const entry: DevErrorEntry = {
        id: `dev-err-${nextId++}`,
        origin: 'backend-api',
        timestamp: new Date().toLocaleTimeString(),
        title: data.error ?? (data.sql ? 'SQL / Database Error' : `HTTP ${status} Server Error`),
        message,
        status: data.status ?? status,
        method: data.method ?? method,
        url: data.url ?? url,
        routeHandler: data.route?.handler,
        file: data.file ?? data.source?.file,
        line: data.line ?? data.source?.line,
        source:
            data.source && Array.isArray(data.source.lines)
                ? {
                      title: data.source.title ?? 'Backend Source',
                      file: data.source.file ?? data.file ?? 'unknown',
                      line: data.source.line ?? data.line,
                      language: data.source.language === 'rust' ? 'rust' : 'text',
                      lines: data.source.lines,
                  }
                : undefined,
        template:
            data.template && Array.isArray(data.template.lines)
                ? {
                      title: data.template.title ?? 'Template',
                      file: data.template.file ?? 'template',
                      line: data.template.line,
                      language: 'text',
                      lines: data.template.lines,
                  }
                : undefined,
        sql: data.sql,
        causes: Array.isArray(data.causes)
            ? data.causes.filter((item): item is string => typeof item === 'string')
            : [],
        frames: Array.isArray(data.frames) ? data.frames : [],
    };

    pushEntry(entry);
}

export function reportFrontendError(
    origin: 'react-render' | 'runtime',
    error: unknown,
    componentStack?: string,
    fallbackLocation?: { file?: string; line?: number; column?: number },
): DevErrorEntry | null {
    if (!import.meta.env.DEV) {
        return null;
    }

    const err = error instanceof Error ? error : new Error(typeof error === 'string' ? error : 'Unknown runtime error');
    const frames = parseJsStackFrames(err.stack);
    const primaryFrame = frames.find((frame) => frame.in_app) ?? frames[0];

    const id = `dev-err-${nextId++}`;
    const entry: DevErrorEntry = {
        id,
        origin,
        timestamp: new Date().toLocaleTimeString(),
        title: err.name || 'Error',
        message: err.message || 'Unhandled frontend error',
        file: primaryFrame?.file ?? fallbackLocation?.file,
        line: primaryFrame?.line ?? fallbackLocation?.line,
        column: primaryFrame?.column ?? fallbackLocation?.column,
        causes: [],
        frames,
        componentStack,
    };

    pushEntry(entry);

    const rawUrl = primaryFrame?.rawUrl ?? fallbackLocation?.file;
    const focusLine = primaryFrame?.line ?? fallbackLocation?.line;
    if (rawUrl && focusLine) {
        void fetchFrontendSourceSnippet(rawUrl, focusLine, 'Frontend Source').then((snippet) => {
            if (snippet) {
                updateEntry(id, { source: snippet });
            }
        });
    }

    return entry;
}

export function formatDevErrorMarkdown(entry: DevErrorEntry): string {
    const lines: string[] = [];
    const scope =
        entry.origin === 'backend-api'
            ? `Backend API (${entry.status ?? 500})`
            : entry.origin === 'react-render'
              ? 'Frontend React Render'
              : 'Frontend Runtime';

    lines.push(`## Taoh Bug Report — ${scope}`);
    lines.push(`- **Type**: \`${entry.title}\``);
    lines.push(`- **Message**: ${entry.message}`);
    if (entry.method && entry.url) {
        lines.push(`- **Request**: \`${entry.method} ${entry.url}\``);
    }
    if (entry.routeHandler) {
        lines.push(`- **Handler**: \`${entry.routeHandler}\``);
    }
    if (entry.file) {
        const loc = entry.line
            ? entry.column
                ? `${entry.file}:${entry.line}:${entry.column}`
                : `${entry.file}:${entry.line}`
            : entry.file;
        lines.push(`- **Location**: \`${loc}\``);
    }

    if (entry.sql) {
        lines.push('\n### SQL & Database Error');
        lines.push(`- **Reason**: ${entry.sql.reason}`);
        if (entry.sql.driver || entry.sql.connection) {
            lines.push(`- **Driver / Connection**: ${entry.sql.driver} / ${entry.sql.connection}`);
        }
        if (entry.sql.code) {
            lines.push(`- **Code**: \`${entry.sql.code}\``);
        }
        if (entry.sql.constraint) {
            lines.push(`- **Constraint**: \`${entry.sql.constraint}\``);
        }
        if (entry.sql.sql) {
            lines.push(`\n\`\`\`sql\n${entry.sql.sql}\n\`\`\``);
        }
        if (entry.sql.hint) {
            lines.push(`\n> **Hint**: ${entry.sql.hint}`);
        }
    }

    if (entry.source && entry.source.lines.length > 0) {
        const loc = entry.source.line ? `${entry.source.file}:${entry.source.line}` : entry.source.file;
        lines.push(`\n### Source (\`${loc}\`)`);
        lines.push(`\`\`\`${entry.source.language}`);
        for (const line of entry.source.lines) {
            const marker = line.current ? '>' : ' ';
            lines.push(`${marker} ${String(line.number).padStart(4, ' ')} | ${line.code}`);
        }
        lines.push('```');
    }

    if (entry.causes.length > 0) {
        lines.push('\n### Caused By');
        for (const cause of entry.causes) {
            lines.push(`- ${cause}`);
        }
    }

    if (entry.frames.length > 0) {
        lines.push('\n### Stack Trace');
        for (const frame of entry.frames.slice(0, 12)) {
            const tag = frame.in_app ? '[APP]' : '[VENDOR]';
            const fn = frame.function ?? '<anonymous>';
            const loc = frame.file ? ` (${frame.file}${frame.line ? `:${frame.line}` : ''})` : '';
            lines.push(`- ${tag} \`${fn}\`${loc}`);
        }
    }

    if (entry.componentStack) {
        lines.push('\n### React Component Stack');
        lines.push(`\`\`\`\n${entry.componentStack.trim()}\n\`\`\``);
    }

    return lines.join('\n');
}
