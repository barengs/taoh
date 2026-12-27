import { useCallback, useEffect, useState } from 'react';

import { useAppSelector } from '@/store/hooks';

interface ProfiledQuery {
    sql: string;
    normalizedSql: string;
    connection: string;
    driver: string;
    durationMs: number;
    location: string;
    slow: boolean;
}

interface NPlusOneWarning {
    normalizedSql: string;
    count: number;
    totalDurationMs: number;
    sampleLocation: string;
}

interface RequestProfile {
    id: number;
    timestamp: string;
    method: string;
    path: string;
    status: number;
    durationMs: number;
    sqlCount: number;
    sqlDurationMs: number;
    queries: ProfiledQuery[];
    nPlusOne: NPlusOneWarning[];
}

interface DebugbarPayload {
    enabled: boolean;
    environment: string;
    taohVersion: string;
    requests: RequestProfile[];
}

type TabKey = 'queries' | 'requests' | 'auth';

/**
 * Floating development-only Debugbar & SQL Query Profiler.
 *
 * Displays per-request SQL queries, execution timing, automatic N+1 warnings,
 * and current Auth/RBAC context. Renders nothing in production builds.
 */
export function DevDebugbar() {
    const [data, setData] = useState<DebugbarPayload | null>(null);
    const [expanded, setExpanded] = useState(false);
    const [activeTab, setActiveTab] = useState<TabKey>('queries');
    const [selectedRequestId, setSelectedRequestId] = useState<number | null>(null);

    const { currentPath, environment, taohVersion } = useAppSelector((state) => state.app);
    const { user } = useAppSelector((state) => state.auth);
    const { roles, permissions } = useAppSelector((state) => state.rbac);

    const fetchProfiles = useCallback(async () => {
        if (!import.meta.env.DEV) {
            return;
        }
        try {
            const response = await fetch('/api/_taoh/debugbar', {
                credentials: 'same-origin',
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) {
                return;
            }
            const payload = (await response.json()) as DebugbarPayload;
            setData(payload);
            setSelectedRequestId((prev) => {
                if (prev && payload.requests.some((r) => r.id === prev)) {
                    return prev;
                }
                return payload.requests[0]?.id ?? null;
            });
        } catch {
            // Silently ignore when dev server is restarting
        }
    }, []);

    useEffect(() => {
        if (!import.meta.env.DEV) {
            return;
        }
        const timer = setTimeout(() => {
            void fetchProfiles();
        }, 120);

        const handleRefresh = () => {
            void fetchProfiles();
        };
        window.addEventListener('taoh:debugbar-refresh', handleRefresh);

        return () => {
            clearTimeout(timer);
            window.removeEventListener('taoh:debugbar-refresh', handleRefresh);
        };
    }, [fetchProfiles, currentPath]);

    const handleClear = async () => {
        try {
            await fetch('/api/_taoh/debugbar', {
                method: 'DELETE',
                credentials: 'same-origin',
            });
            setData((prev) => (prev ? { ...prev, requests: [] } : null));
            setSelectedRequestId(null);
        } catch {
            // ignore
        }
    };

    if (!import.meta.env.DEV || !data?.enabled) {
        return null;
    }

    const latest = data.requests[0] ?? null;
    const selected = data.requests.find((r) => r.id === selectedRequestId) ?? latest;
    const totalNPlusOne = data.requests.reduce((acc, req) => acc + req.nPlusOne.length, 0);

    return (
        <div className="fixed bottom-3 left-3 z-[9990] font-mono text-xs">
            {!expanded ? (
                <button
                    type="button"
                    onClick={() => {
                        setExpanded(true);
                        void fetchProfiles();
                    }}
                    className="flex cursor-pointer items-center gap-2.5 rounded-full border border-neutral-300 bg-white/95 px-3.5 py-1.5 text-neutral-900 shadow-lg backdrop-blur-xs transition hover:border-[#DC2626] dark:border-neutral-700 dark:bg-[#171716]/95 dark:text-neutral-100"
                >
                    <span className="rounded bg-[#DC2626] px-1.5 py-0.5 text-[10px] font-bold text-white">TAOH</span>
                    {latest ? (
                        <>
                            <span
                                className={`font-semibold ${
                                    latest.status >= 500
                                        ? 'text-red-600'
                                        : latest.status >= 400
                                          ? 'text-amber-600'
                                          : 'text-emerald-600 dark:text-emerald-400'
                                }`}
                            >
                                {latest.status}
                            </span>
                            <span className="max-w-[160px] truncate text-neutral-600 dark:text-neutral-300">
                                {latest.method} {latest.path}
                            </span>
                            <span className="text-neutral-400">·</span>
                            <span>{latest.durationMs.toFixed(1)} ms</span>
                            <span className="text-neutral-400">·</span>
                            <span>
                                {latest.sqlCount} SQL ({latest.sqlDurationMs.toFixed(1)} ms)
                            </span>
                        </>
                    ) : (
                        <span className="text-neutral-500">Debugbar</span>
                    )}
                    {totalNPlusOne > 0 && (
                        <span className="rounded bg-amber-500 px-1.5 py-0.5 text-[10px] font-bold text-white">
                            N+1 ({totalNPlusOne})
                        </span>
                    )}
                </button>
            ) : (
                <div className="flex max-h-[60vh] w-[min(92vw,860px)] flex-col overflow-hidden rounded-xl border border-neutral-300 bg-white text-neutral-900 shadow-2xl dark:border-neutral-700 dark:bg-[#141413] dark:text-neutral-100">
                    <div
                        className="h-1 w-full shrink-0"
                        style={{
                            background: 'repeating-linear-gradient(90deg, #dc2626 0 24px, #ffffff 24px 38px)',
                        }}
                    />
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-neutral-200 bg-neutral-50 px-4 py-2 dark:border-neutral-800 dark:bg-[#1b1b19]">
                        <div className="flex items-center gap-2">
                            <span className="rounded bg-[#DC2626] px-1.5 py-0.5 text-[10px] font-bold text-white">
                                TAOH DEBUGBAR
                            </span>
                            <button
                                type="button"
                                onClick={() => setActiveTab('queries')}
                                className={`cursor-pointer rounded px-2 py-1 text-[11px] ${
                                    activeTab === 'queries'
                                        ? 'bg-neutral-900 text-white dark:bg-neutral-100 dark:text-neutral-950'
                                        : 'text-neutral-600 hover:bg-neutral-200 dark:text-neutral-400 dark:hover:bg-neutral-800'
                                }`}
                            >
                                SQL Queries ({selected?.sqlCount ?? 0})
                            </button>
                            <button
                                type="button"
                                onClick={() => setActiveTab('requests')}
                                className={`cursor-pointer rounded px-2 py-1 text-[11px] ${
                                    activeTab === 'requests'
                                        ? 'bg-neutral-900 text-white dark:bg-neutral-100 dark:text-neutral-950'
                                        : 'text-neutral-600 hover:bg-neutral-200 dark:text-neutral-400 dark:hover:bg-neutral-800'
                                }`}
                            >
                                Requests ({data.requests.length})
                            </button>
                            <button
                                type="button"
                                onClick={() => setActiveTab('auth')}
                                className={`cursor-pointer rounded px-2 py-1 text-[11px] ${
                                    activeTab === 'auth'
                                        ? 'bg-neutral-900 text-white dark:bg-neutral-100 dark:text-neutral-950'
                                        : 'text-neutral-600 hover:bg-neutral-200 dark:text-neutral-400 dark:hover:bg-neutral-800'
                                }`}
                            >
                                Auth &amp; App
                            </button>
                        </div>
                        <div className="flex items-center gap-2">
                            <button
                                type="button"
                                onClick={() => void fetchProfiles()}
                                className="cursor-pointer rounded border border-neutral-300 px-2 py-0.5 text-[11px] hover:border-[#DC2626] dark:border-neutral-700"
                            >
                                Refresh
                            </button>
                            <button
                                type="button"
                                onClick={() => void handleClear()}
                                className="cursor-pointer rounded border border-neutral-300 px-2 py-0.5 text-[11px] hover:border-[#DC2626] dark:border-neutral-700"
                            >
                                Clear
                            </button>
                            <button
                                type="button"
                                onClick={() => setExpanded(false)}
                                className="cursor-pointer rounded bg-neutral-200 px-2 py-0.5 text-[11px] text-neutral-800 hover:bg-neutral-300 dark:bg-neutral-800 dark:text-neutral-200"
                            >
                                Tutup
                            </button>
                        </div>
                    </div>

                    <div className="flex-1 overflow-y-auto p-4">
                        {activeTab === 'queries' && (
                            <div className="space-y-3">
                                {selected ? (
                                    <>
                                        <div className="flex flex-wrap items-center justify-between gap-2 rounded border border-neutral-200 bg-neutral-50 px-3 py-2 text-[11px] dark:border-neutral-800 dark:bg-neutral-900">
                                            <span>
                                                <strong>{selected.method}</strong> {selected.path} · HTTP{' '}
                                                {selected.status}
                                            </span>
                                            <span className="text-neutral-500">
                                                Total {selected.durationMs.toFixed(2)} ms · {selected.sqlCount} query (
                                                {selected.sqlDurationMs.toFixed(2)} ms)
                                            </span>
                                        </div>

                                        {selected.nPlusOne.length > 0 && (
                                            <div className="space-y-1.5 rounded border border-amber-300 bg-amber-50 p-3 text-[11px] text-amber-950 dark:border-amber-800 dark:bg-amber-950/40 dark:text-amber-200">
                                                <div className="font-bold">
                                                    Peringatan Potensi N+1 Query ({selected.nPlusOne.length})
                                                </div>
                                                {selected.nPlusOne.map((warn, idx) => (
                                                    <div key={`${warn.normalizedSql}-${idx}`} className="space-y-0.5">
                                                        <div>
                                                            Dieksekusi <strong>{warn.count}x</strong> (
                                                            {warn.totalDurationMs.toFixed(2)} ms) dari{' '}
                                                            <span className="underline">{warn.sampleLocation}</span>
                                                        </div>
                                                        <div className="truncate text-[10px] opacity-80">
                                                            {warn.normalizedSql}
                                                        </div>
                                                    </div>
                                                ))}
                                            </div>
                                        )}

                                        {selected.queries.length === 0 ? (
                                            <p className="text-neutral-500">Tidak ada query SQL pada request ini.</p>
                                        ) : (
                                            <div className="space-y-2">
                                                {selected.queries.map((q, idx) => (
                                                    <div
                                                        key={`${q.location}-${idx}`}
                                                        className={`rounded border p-2.5 ${
                                                            q.slow
                                                                ? 'border-red-300 bg-red-50/70 dark:border-red-900 dark:bg-red-950/30'
                                                                : 'border-neutral-200 bg-neutral-50/70 dark:border-neutral-800 dark:bg-neutral-900/60'
                                                        }`}
                                                    >
                                                        <div className="mb-1 flex flex-wrap items-center justify-between gap-2 text-[10px] text-neutral-500">
                                                            <span>
                                                                #{idx + 1} · {q.driver} ({q.connection}) · {q.location}
                                                            </span>
                                                            <span
                                                                className={`font-semibold ${
                                                                    q.slow ? 'text-red-600' : 'text-emerald-600'
                                                                }`}
                                                            >
                                                                {q.durationMs.toFixed(2)} ms {q.slow ? '(SLOW)' : ''}
                                                            </span>
                                                        </div>
                                                        <pre className="m-0 overflow-x-auto whitespace-pre-wrap break-words text-[11px] text-neutral-900 dark:text-neutral-100">
                                                            {q.sql}
                                                        </pre>
                                                    </div>
                                                ))}
                                            </div>
                                        )}
                                    </>
                                ) : (
                                    <p className="text-neutral-500">Belum ada request yang tercatat.</p>
                                )}
                            </div>
                        )}

                        {activeTab === 'requests' && (
                            <div className="divide-y divide-neutral-200 dark:divide-neutral-800">
                                {data.requests.length === 0 ? (
                                    <p className="text-neutral-500">Belum ada request yang tercatat.</p>
                                ) : (
                                    data.requests.map((req) => (
                                        <button
                                            key={req.id}
                                            type="button"
                                            onClick={() => {
                                                setSelectedRequestId(req.id);
                                                setActiveTab('queries');
                                            }}
                                            className={`flex w-full cursor-pointer items-center justify-between gap-3 px-2 py-2 text-left text-[11px] transition hover:bg-neutral-100 dark:hover:bg-neutral-900 ${
                                                selected?.id === req.id ? 'bg-rose-50 dark:bg-rose-950/30' : ''
                                            }`}
                                        >
                                            <div className="flex min-w-0 items-center gap-2">
                                                <span
                                                    className={`rounded px-1.5 py-0.5 text-[10px] font-bold ${
                                                        req.status >= 500
                                                            ? 'bg-red-600 text-white'
                                                            : req.status >= 400
                                                              ? 'bg-amber-500 text-white'
                                                              : 'bg-emerald-600 text-white'
                                                    }`}
                                                >
                                                    {req.status}
                                                </span>
                                                <span className="font-semibold">{req.method}</span>
                                                <span className="truncate">{req.path}</span>
                                                {req.nPlusOne.length > 0 && (
                                                    <span className="rounded bg-amber-500 px-1.5 py-0.5 text-[9px] font-bold text-white">
                                                        N+1
                                                    </span>
                                                )}
                                            </div>
                                            <span className="shrink-0 text-neutral-500">
                                                {req.durationMs.toFixed(1)} ms · {req.sqlCount} SQL
                                            </span>
                                        </button>
                                    ))
                                )}
                            </div>
                        )}

                        {activeTab === 'auth' && (
                            <div className="grid gap-3 text-[11px] sm:grid-cols-2">
                                <div className="space-y-1 rounded border border-neutral-200 p-3 dark:border-neutral-800">
                                    <div className="font-bold text-neutral-500">Aplikasi</div>
                                    <div>Environment: {environment || data.environment}</div>
                                    <div>Taoh Version: {taohVersion || data.taohVersion}</div>
                                    <div>Active Route: {currentPath}</div>
                                </div>
                                <div className="space-y-1 rounded border border-neutral-200 p-3 dark:border-neutral-800">
                                    <div className="font-bold text-neutral-500">Auth &amp; RBAC</div>
                                    <div>User: {user ? `${user.name} (${user.email})` : 'Guest'}</div>
                                    <div>Roles: {roles.length > 0 ? roles.join(', ') : '-'}</div>
                                    <div>Permissions: {permissions.length > 0 ? permissions.join(', ') : '-'}</div>
                                </div>
                            </div>
                        )}
                    </div>
                </div>
            )}
        </div>
    );
}
