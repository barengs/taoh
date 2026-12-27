import { useEffect, useState } from 'react';

import {
    clearDevErrors,
    dismissDevError,
    formatDevErrorMarkdown,
    reportFrontendError,
    subscribeDevErrors,
    type DevErrorEntry,
} from '@/services/devErrors';

function originBadge(entry: DevErrorEntry): { label: string; className: string } {
    if (entry.sql) {
        return { label: `SQL ERROR · HTTP ${entry.status ?? 500}`, className: 'bg-[#DC2626] text-white' };
    }
    if (entry.origin === 'backend-api') {
        return { label: `BACKEND · HTTP ${entry.status ?? 500}`, className: 'bg-[#DC2626] text-white' };
    }
    if (entry.origin === 'react-render') {
        return { label: 'FRONTEND · REACT', className: 'bg-amber-600 text-white' };
    }
    return { label: 'FRONTEND · RUNTIME', className: 'bg-amber-600 text-white' };
}

/**
 * Development-only interactive bug inspector overlay.
 *
 * Captures backend 5xx/SQL debug payloads (including Rust source lines & SQL
 * query diagnostics) as well as unhandled frontend runtime errors & promise
 * rejections. Renders nothing in production builds.
 */
export function DevErrorOverlay() {
    const [entries, setEntries] = useState<DevErrorEntry[]>([]);
    const [selectedId, setSelectedId] = useState<string | null>(null);
    const [open, setOpen] = useState(false);
    const [copied, setCopied] = useState(false);

    useEffect(() => {
        if (!import.meta.env.DEV) {
            return;
        }

        let previousCount = 0;
        const unsubscribe = subscribeDevErrors((next) => {
            setEntries(next);
            if (next.length > previousCount && next[0]) {
                setSelectedId(next[0].id);
                setOpen(true);
            } else if (next.length === 0) {
                setSelectedId(null);
                setOpen(false);
            }
            previousCount = next.length;
        });

        const handleWindowError = (event: ErrorEvent) => {
            const err = event.error instanceof Error ? event.error : new Error(event.message || 'Unhandled error');
            reportFrontendError('runtime', err, undefined, {
                file: event.filename || undefined,
                line: event.lineno || undefined,
                column: event.colno || undefined,
            });
        };

        const handleUnhandledRejection = (event: PromiseRejectionEvent) => {
            // Backend 5xx ApiErrors are already reported directly by `apiRequest`
            if (
                typeof event.reason === 'object' &&
                event.reason !== null &&
                'name' in event.reason &&
                (event.reason as { name?: unknown }).name === 'ApiError' &&
                'status' in event.reason &&
                typeof (event.reason as { status?: unknown }).status === 'number' &&
                (event.reason as { status: number }).status >= 500
            ) {
                return;
            }
            reportFrontendError('runtime', event.reason);
        };

        window.addEventListener('error', handleWindowError);
        window.addEventListener('unhandledrejection', handleUnhandledRejection);

        return () => {
            unsubscribe();
            window.removeEventListener('error', handleWindowError);
            window.removeEventListener('unhandledrejection', handleUnhandledRejection);
        };
    }, []);

    useEffect(() => {
        if (!open) {
            return;
        }
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                setOpen(false);
            }
        };
        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [open]);

    if (!import.meta.env.DEV || entries.length === 0) {
        return null;
    }

    const active = entries.find((item) => item.id === selectedId) ?? entries[0];
    if (!active) {
        return null;
    }

    if (!open) {
        return (
            <button
                type="button"
                onClick={() => setOpen(true)}
                className="fixed right-4 bottom-4 z-[9999] flex cursor-pointer items-center gap-2 rounded-full border border-red-400/50 bg-[#DC2626] px-4 py-2 font-mono text-xs font-semibold text-white shadow-lg transition hover:bg-[#b91c1c]"
            >
                <span className="h-2 w-2 rounded-full bg-white" />
                <span>
                    {entries.length} {entries.length === 1 ? 'Bug' : 'Bugs'} · Inspeksi
                </span>
            </button>
        );
    }

    const badge = originBadge(active);
    const locationText = active.file
        ? `${active.file}${active.line ? `:${active.line}` : ''}${active.column ? `:${active.column}` : ''}`
        : null;

    const handleCopy = () => {
        if (typeof navigator === 'undefined' || !navigator.clipboard) {
            return;
        }
        void navigator.clipboard.writeText(formatDevErrorMarkdown(active)).then(() => {
            setCopied(true);
            setTimeout(() => setCopied(false), 1800);
        });
    };

    return (
        <div
            role="dialog"
            aria-modal="true"
            aria-label="Taoh Development Bug Inspector"
            className="fixed inset-0 z-[9999] flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs"
        >
            <div className="flex max-h-[92vh] w-full max-w-5xl flex-col overflow-hidden rounded-xl border border-neutral-300 bg-[#fafafa] text-[#171717] shadow-2xl dark:border-neutral-700 dark:bg-[#141413] dark:text-[#f4f4f5]">
                <div
                    className="h-1 w-full shrink-0"
                    style={{
                        background: 'repeating-linear-gradient(90deg, #dc2626 0 28px, #ffffff 28px 44px)',
                    }}
                />

                {/* Header */}
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-neutral-200 bg-white px-5 py-3.5 dark:border-neutral-800 dark:bg-[#1a1a19]">
                    <div className="flex flex-wrap items-center gap-2 font-mono text-xs">
                        <span className={`rounded px-2 py-0.5 font-bold ${badge.className}`}>{badge.label}</span>
                        <span className="font-semibold text-[#DC2626]">TAOH DEV</span>
                        <span className="text-neutral-500">{active.timestamp}</span>
                    </div>
                    <div className="flex items-center gap-2">
                        <button
                            type="button"
                            onClick={handleCopy}
                            className="cursor-pointer rounded border border-neutral-300 bg-white px-3 py-1 text-xs font-medium hover:border-[#DC2626] hover:text-[#DC2626] dark:border-neutral-700 dark:bg-neutral-900"
                        >
                            {copied ? 'Tersalin!' : 'Salin Markdown'}
                        </button>
                        <button
                            type="button"
                            onClick={() => dismissDevError(active.id)}
                            className="cursor-pointer rounded border border-neutral-300 bg-white px-3 py-1 text-xs font-medium hover:border-neutral-500 dark:border-neutral-700 dark:bg-neutral-900"
                        >
                            Abaikan
                        </button>
                        <button
                            type="button"
                            onClick={() => setOpen(false)}
                            className="cursor-pointer rounded bg-neutral-900 px-3 py-1 text-xs font-medium text-white hover:bg-neutral-700 dark:bg-neutral-200 dark:text-neutral-950"
                        >
                            Tutup (Esc)
                        </button>
                    </div>
                </div>

                {/* Multi-error switcher */}
                {entries.length > 1 && (
                    <div className="flex items-center gap-2 overflow-x-auto border-b border-neutral-200 bg-neutral-100/80 px-5 py-2 dark:border-neutral-800 dark:bg-neutral-900/60">
                        {entries.map((entry, idx) => (
                            <button
                                key={entry.id}
                                type="button"
                                onClick={() => setSelectedId(entry.id)}
                                className={`shrink-0 cursor-pointer rounded px-2.5 py-1 font-mono text-[11px] transition ${
                                    entry.id === active.id
                                        ? 'bg-[#DC2626] font-semibold text-white'
                                        : 'bg-white text-neutral-600 hover:bg-neutral-200 dark:bg-neutral-800 dark:text-neutral-300'
                                }`}
                            >
                                #{idx + 1} {entry.sql ? 'SQL' : entry.origin === 'backend-api' ? 'API' : 'JS'}:{' '}
                                {entry.title.slice(0, 26)}
                            </button>
                        ))}
                        <button
                            type="button"
                            onClick={clearDevErrors}
                            className="ml-auto shrink-0 cursor-pointer text-[11px] font-medium text-neutral-500 hover:text-[#DC2626]"
                        >
                            Bersihkan Semua
                        </button>
                    </div>
                )}

                {/* Scrollable Body */}
                <div className="flex-1 space-y-5 overflow-y-auto p-5">
                    <div className="space-y-2">
                        <h2 className="break-words text-xl font-semibold text-neutral-950 dark:text-white">
                            {active.title}
                        </h2>
                        <p className="break-words text-sm font-medium text-red-700 dark:text-red-400">
                            {active.message}
                        </p>
                        {locationText && (
                            <div className="font-mono text-xs text-neutral-500 dark:text-neutral-400">
                                Lokasi: <span className="text-neutral-900 dark:text-neutral-200">{locationText}</span>
                            </div>
                        )}
                        {active.method && active.url && (
                            <div className="flex flex-wrap items-center gap-2 rounded-md border border-neutral-200 bg-white px-3 py-2 font-mono text-xs dark:border-neutral-800 dark:bg-neutral-900">
                                {active.status && (
                                    <span className="rounded bg-[#DC2626] px-1.5 py-0.5 font-bold text-white">
                                        {active.status}
                                    </span>
                                )}
                                <span className="rounded bg-neutral-200 px-1.5 py-0.5 font-semibold text-neutral-900 dark:bg-neutral-800 dark:text-neutral-100">
                                    {active.method}
                                </span>
                                <span className="break-all text-neutral-800 dark:text-neutral-200">{active.url}</span>
                                {active.routeHandler && (
                                    <span className="ml-auto text-neutral-500">handler: {active.routeHandler}</span>
                                )}
                            </div>
                        )}
                    </div>

                    {/* SQL Diagnostics */}
                    {active.sql && (
                        <section className="overflow-hidden rounded-lg border border-red-200 bg-white dark:border-red-900/60 dark:bg-neutral-900">
                            <div className="flex flex-wrap items-center gap-2 border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 font-mono text-xs dark:border-neutral-800 dark:bg-neutral-950">
                                <span className="font-semibold text-neutral-900 dark:text-white">
                                    SQL &amp; Database Error
                                </span>
                                {active.sql.driver && (
                                    <span className="rounded bg-[#DC2626] px-2 py-0.5 font-semibold text-white">
                                        {active.sql.driver}
                                    </span>
                                )}
                                {active.sql.connection && (
                                    <span className="rounded bg-neutral-200 px-2 py-0.5 text-neutral-700 dark:bg-neutral-800 dark:text-neutral-300">
                                        conn: {active.sql.connection}
                                    </span>
                                )}
                                {active.sql.code && (
                                    <span className="rounded bg-rose-100 px-2 py-0.5 font-semibold text-rose-800 dark:bg-rose-950 dark:text-rose-300">
                                        code: {active.sql.code}
                                    </span>
                                )}
                                {active.sql.constraint && (
                                    <span className="rounded bg-neutral-200 px-2 py-0.5 text-neutral-700 dark:bg-neutral-800 dark:text-neutral-300">
                                        constraint: {active.sql.constraint}
                                    </span>
                                )}
                                {typeof active.sql.elapsed_us === 'number' && (
                                    <span className="ml-auto text-neutral-500">
                                        {(active.sql.elapsed_us / 1000).toFixed(2)} ms
                                    </span>
                                )}
                            </div>
                            <div className="border-b border-neutral-100 px-4 py-3 text-xs font-medium text-red-700 dark:border-neutral-800 dark:text-red-300">
                                {active.sql.reason}
                            </div>
                            {active.sql.sql && (
                                <pre className="m-0 overflow-x-auto bg-neutral-950 p-4 font-mono text-xs leading-6 text-neutral-100 whitespace-pre-wrap break-words">
                                    {active.sql.sql}
                                </pre>
                            )}
                            {active.sql.bindings.length > 0 && (
                                <div className="border-t border-neutral-200 bg-neutral-50 px-4 py-2 font-mono text-[11px] text-neutral-600 dark:border-neutral-800 dark:bg-neutral-950 dark:text-neutral-400">
                                    <strong className="text-neutral-900 dark:text-neutral-200">Bindings: </strong>
                                    {active.sql.bindings.map((b, i) => (
                                        <span key={`${b.type_name}-${i}`} className="mr-3 inline-block">
                                            ${i + 1} = {b.value ?? '(redacted)'} <em>({b.type_name})</em>
                                        </span>
                                    ))}
                                </div>
                            )}
                            {active.sql.hint && (
                                <div className="border-t border-red-200 bg-red-50 px-4 py-3 text-xs text-red-900 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-200">
                                    <strong>Saran Perbaikan:</strong> {active.sql.hint}
                                </div>
                            )}
                        </section>
                    )}

                    {/* Source Code Snippet */}
                    {active.source && active.source.lines.length > 0 && (
                        <section className="overflow-hidden rounded-lg border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900">
                            <div className="flex items-center justify-between border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 font-mono text-xs dark:border-neutral-800 dark:bg-neutral-950">
                                <span className="font-semibold text-neutral-800 dark:text-neutral-200">
                                    {active.source.title} · {active.source.file}
                                    {active.source.line ? `:${active.source.line}` : ''}
                                </span>
                                <span className="uppercase text-neutral-500">{active.source.language}</span>
                            </div>
                            <div className="overflow-x-auto font-mono text-xs leading-6">
                                <pre className="m-0 py-2">
                                    {active.source.lines.map((line) => (
                                        <div
                                            key={line.number}
                                            className={`flex px-4 ${
                                                line.current
                                                    ? 'bg-rose-100 font-semibold text-rose-950 dark:bg-rose-950/75 dark:text-rose-100'
                                                    : 'text-neutral-800 dark:text-neutral-200'
                                            }`}
                                        >
                                            <span className="mr-4 inline-block w-11 shrink-0 select-none text-right text-neutral-400">
                                                {line.current ? `> ${line.number}` : line.number}
                                            </span>
                                            <span className="whitespace-pre">{line.code}</span>
                                        </div>
                                    ))}
                                </pre>
                            </div>
                        </section>
                    )}

                    {/* Template Snippet */}
                    {active.template && active.template.lines.length > 0 && (
                        <section className="overflow-hidden rounded-lg border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900">
                            <div className="border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 font-mono text-xs font-semibold dark:border-neutral-800 dark:bg-neutral-950">
                                Template · {active.template.file}
                                {active.template.line ? `:${active.template.line}` : ''}
                            </div>
                            <div className="overflow-x-auto font-mono text-xs leading-6">
                                <pre className="m-0 py-2">
                                    {active.template.lines.map((line) => (
                                        <div
                                            key={line.number}
                                            className={`flex px-4 ${
                                                line.current
                                                    ? 'bg-rose-100 font-semibold text-rose-950 dark:bg-rose-950/75 dark:text-rose-100'
                                                    : 'text-neutral-800 dark:text-neutral-200'
                                            }`}
                                        >
                                            <span className="mr-4 inline-block w-11 shrink-0 select-none text-right text-neutral-400">
                                                {line.current ? `> ${line.number}` : line.number}
                                            </span>
                                            <span className="whitespace-pre">{line.code}</span>
                                        </div>
                                    ))}
                                </pre>
                            </div>
                        </section>
                    )}

                    {/* Causes */}
                    {active.causes.length > 0 && (
                        <section className="rounded-lg border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
                            <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-neutral-500">
                                Caused By
                            </h3>
                            <ol className="list-decimal space-y-1 pl-5 font-mono text-xs text-neutral-800 dark:text-neutral-200">
                                {active.causes.map((cause, i) => (
                                    <li key={`${cause}-${i}`} className="break-words">
                                        {cause}
                                    </li>
                                ))}
                            </ol>
                        </section>
                    )}

                    {/* Stack Trace */}
                    {active.frames.length > 0 && (
                        <details
                            open={active.frames.some((f) => f.in_app)}
                            className="overflow-hidden rounded-lg border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900"
                        >
                            <summary className="cursor-pointer border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 font-mono text-xs font-semibold dark:border-neutral-800 dark:bg-neutral-950">
                                Stack Trace ({active.frames.length} frames ·{' '}
                                {active.frames.filter((f) => f.in_app).length} app)
                            </summary>
                            <ol className="divide-y divide-neutral-100 font-mono text-xs dark:divide-neutral-800">
                                {active.frames.map((frame, index) => (
                                    <li
                                        key={`${frame.file ?? 'frame'}-${frame.line ?? 0}-${index}`}
                                        className={`flex items-start gap-3 px-4 py-2 ${
                                            frame.in_app
                                                ? 'bg-rose-50/70 text-neutral-950 dark:bg-rose-950/30 dark:text-white'
                                                : 'text-neutral-500'
                                        }`}
                                    >
                                        <span
                                            className={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-bold ${
                                                frame.in_app
                                                    ? 'bg-[#DC2626] text-white'
                                                    : 'bg-neutral-200 text-neutral-600 dark:bg-neutral-800 dark:text-neutral-400'
                                            }`}
                                        >
                                            {frame.in_app ? 'APP' : 'VENDOR'}
                                        </span>
                                        <div className="min-w-0 break-all">
                                            <div className="font-semibold">{frame.function ?? '<unknown>'}</div>
                                            {frame.file && (
                                                <div className="text-neutral-500 dark:text-neutral-400">
                                                    {frame.file}
                                                    {frame.line ? `:${frame.line}` : ''}
                                                    {frame.column ? `:${frame.column}` : ''}
                                                </div>
                                            )}
                                        </div>
                                    </li>
                                ))}
                            </ol>
                        </details>
                    )}
                </div>
            </div>
        </div>
    );
}
