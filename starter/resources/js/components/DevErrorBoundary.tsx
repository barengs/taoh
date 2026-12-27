import { Component, type ErrorInfo, type ReactNode } from 'react';

import ErrorPage from '@/pages/Error';
import {
    fetchFrontendSourceSnippet,
    formatDevErrorMarkdown,
    parseJsStackFrames,
    type DevErrorEntry,
    type DevSourceSnippet,
} from '@/services/devErrors';

interface Props {
    children: ReactNode;
}

interface State {
    entry: DevErrorEntry | null;
    snippet: DevSourceSnippet | null;
    copied: boolean;
}

/**
 * Catches uncaught React render errors so development shows an actionable code
 * frame & stack trace instead of a blank white screen, while production renders
 * a safe 500 fallback page.
 */
export class DevErrorBoundary extends Component<Props, State> {
    public override state: State = {
        entry: null,
        snippet: null,
        copied: false,
    };

    public static getDerivedStateFromError(error: Error): Partial<State> {
        const frames = parseJsStackFrames(error.stack);
        const primary = frames.find((frame) => frame.in_app) ?? frames[0];

        return {
            entry: {
                id: 'react-boundary',
                origin: 'react-render',
                timestamp: new Date().toLocaleTimeString(),
                title: error.name || 'RenderError',
                message: error.message || 'Terjadi kesalahan saat merender komponen React.',
                file: primary?.file ?? undefined,
                line: primary?.line ?? undefined,
                column: primary?.column ?? undefined,
                causes: [],
                frames,
            },
            snippet: null,
            copied: false,
        };
    }

    public override componentDidCatch(error: Error, info: ErrorInfo): void {
        if (!import.meta.env.DEV) {
            return;
        }

        const frames = parseJsStackFrames(error.stack);
        const primary = frames.find((frame) => frame.in_app) ?? frames[0];

        this.setState((prev) =>
            prev.entry
                ? {
                      entry: {
                          ...prev.entry,
                          componentStack: info.componentStack ?? undefined,
                      },
                  }
                : null,
        );

        if (primary?.rawUrl && primary.line) {
            void fetchFrontendSourceSnippet(primary.rawUrl, primary.line, 'React Component Source').then((snippet) => {
                if (snippet) {
                    this.setState((prev) => ({
                        snippet,
                        entry: prev.entry ? { ...prev.entry, source: snippet } : null,
                    }));
                }
            });
        }
    }

    private readonly handleReset = () => {
        this.setState({ entry: null, snippet: null, copied: false });
    };

    private readonly handleCopy = () => {
        if (!this.state.entry || typeof navigator === 'undefined' || !navigator.clipboard) {
            return;
        }
        const markdown = formatDevErrorMarkdown(this.state.entry);
        void navigator.clipboard.writeText(markdown).then(() => {
            this.setState({ copied: true });
            setTimeout(() => this.setState({ copied: false }), 1800);
        });
    };

    public override render(): ReactNode {
        const { entry, snippet, copied } = this.state;
        if (!entry) {
            return this.props.children;
        }

        if (!import.meta.env.DEV) {
            return (
                <ErrorPage
                    error={{ status: 500, message: 'Terjadi kesalahan internal pada aplikasi.' }}
                    onNavigateHome={() => {
                        window.location.href = '/';
                    }}
                />
            );
        }

        const activeSnippet = snippet ?? entry.source;
        const locationText = entry.file
            ? `${entry.file}${entry.line ? `:${entry.line}` : ''}${entry.column ? `:${entry.column}` : ''}`
            : null;

        return (
            <div className="min-h-screen bg-[#fafafa] text-[#171717] dark:bg-[#121212] dark:text-[#f4f4f5]">
                <div
                    className="h-1 w-full"
                    style={{
                        background: 'repeating-linear-gradient(90deg, #dc2626 0 28px, #ffffff 28px 44px)',
                    }}
                />
                <div className="mx-auto max-w-5xl space-y-6 px-6 py-8">
                    <header className="flex flex-wrap items-start justify-between gap-4 border-b border-neutral-200 pb-6 dark:border-neutral-800">
                        <div className="space-y-2">
                            <div className="flex flex-wrap items-center gap-2 font-mono text-xs">
                                <span className="rounded bg-[#DC2626] px-2 py-0.5 font-bold text-white">
                                    FRONTEND · REACT RENDER
                                </span>
                                <span className="text-neutral-500">{entry.timestamp}</span>
                            </div>
                            <h1 className="text-2xl font-semibold text-neutral-950 dark:text-white">{entry.title}</h1>
                            <p className="text-base text-red-700 dark:text-red-400">{entry.message}</p>
                            {locationText && (
                                <p className="font-mono text-xs text-neutral-500 dark:text-neutral-400">
                                    {locationText}
                                </p>
                            )}
                        </div>
                        <div className="flex flex-wrap items-center gap-2">
                            <button
                                type="button"
                                onClick={this.handleCopy}
                                className="cursor-pointer rounded border border-neutral-300 bg-white px-3 py-1.5 text-xs font-medium hover:border-[#DC2626] hover:text-[#DC2626] dark:border-neutral-700 dark:bg-neutral-900"
                            >
                                {copied ? 'Tersalin!' : 'Salin Laporan Bug (Markdown)'}
                            </button>
                            <button
                                type="button"
                                onClick={this.handleReset}
                                className="cursor-pointer rounded bg-[#DC2626] px-3 py-1.5 text-xs font-medium text-white hover:bg-[#b91c1c]"
                            >
                                Coba Reset Komponen
                            </button>
                            <button
                                type="button"
                                onClick={() => window.location.reload()}
                                className="cursor-pointer rounded border border-neutral-300 bg-white px-3 py-1.5 text-xs font-medium dark:border-neutral-700 dark:bg-neutral-900"
                            >
                                Muat Ulang Halaman
                            </button>
                        </div>
                    </header>

                    {activeSnippet && activeSnippet.lines.length > 0 && (
                        <section className="overflow-hidden rounded-lg border border-neutral-200 bg-white shadow-xs dark:border-neutral-800 dark:bg-neutral-900">
                            <div className="flex items-center justify-between border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 font-mono text-xs dark:border-neutral-800 dark:bg-neutral-950">
                                <span className="font-semibold text-neutral-700 dark:text-neutral-200">
                                    {activeSnippet.file}
                                    {activeSnippet.line ? `:${activeSnippet.line}` : ''}
                                </span>
                                <span className="text-neutral-500">Baris bermasalah ditandai merah</span>
                            </div>
                            <div className="overflow-x-auto font-mono text-xs leading-6">
                                <pre className="m-0 py-2">
                                    {activeSnippet.lines.map((line) => (
                                        <div
                                            key={line.number}
                                            className={`flex px-4 ${
                                                line.current
                                                    ? 'bg-rose-100 font-semibold text-rose-950 dark:bg-rose-950/70 dark:text-rose-100'
                                                    : 'text-neutral-800 dark:text-neutral-200'
                                            }`}
                                        >
                                            <span className="mr-4 inline-block w-10 shrink-0 select-none text-right text-neutral-400">
                                                {line.current ? `> ${line.number}` : line.number}
                                            </span>
                                            <span className="whitespace-pre">{line.code}</span>
                                        </div>
                                    ))}
                                </pre>
                            </div>
                        </section>
                    )}

                    {entry.frames.length > 0 && (
                        <section className="overflow-hidden rounded-lg border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900">
                            <div className="border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 text-xs font-semibold dark:border-neutral-800 dark:bg-neutral-950">
                                Stack Trace ({entry.frames.length} frames)
                            </div>
                            <ol className="divide-y divide-neutral-100 font-mono text-xs dark:divide-neutral-800">
                                {entry.frames.map((frame, index) => (
                                    <li
                                        key={`${frame.file ?? 'frame'}-${frame.line ?? 0}-${index}`}
                                        className={`flex items-start gap-3 px-4 py-2.5 ${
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
                                            <div className="font-semibold">{frame.function ?? '<anonymous>'}</div>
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
                        </section>
                    )}

                    {entry.componentStack && (
                        <details
                            open
                            className="overflow-hidden rounded-lg border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900"
                        >
                            <summary className="cursor-pointer border-b border-neutral-200 bg-neutral-50 px-4 py-2.5 text-xs font-semibold dark:border-neutral-800 dark:bg-neutral-950">
                                React Component Stack
                            </summary>
                            <pre className="overflow-x-auto p-4 font-mono text-xs text-neutral-700 dark:text-neutral-300">
                                {entry.componentStack.trim()}
                            </pre>
                        </details>
                    )}
                </div>
            </div>
        );
    }
}
