import { useCallback, useEffect, useState } from 'react';

import { Can } from '@/components/Can';
import { DataTable } from '@/components/ui/DataTable';
import { FileUpload } from '@/components/ui/FileUpload';
import { Link } from '@/router';
import { apiRequest } from '@/services/api';
import { useRealtimeSnapshot } from '@/services/realtime';
import { useAppDispatch } from '@/store/hooks';
import { pushToast } from '@/store/slices/toastSlice';
import type { PluginMeta } from '@/types/app';

import taohLogo from '../../../images/taoh-logo.png';

interface FailedJobSummary {
    id: number;
    queue: string;
    failedAt: string;
}

interface SystemMonitorPayload {
    app: string;
    environment: string;
    taohVersion: string;
    databaseOk: boolean;
    pendingJobs: number;
    failedJobs: number;
    recentFailedJobs: FailedJobSummary[];
    plugins: PluginMeta[];
}

export default function SystemMonitor() {
    const dispatch = useAppDispatch();
    const [monitor, setMonitor] = useState<SystemMonitorPayload | null>(null);
    const { snapshot, connected } = useRealtimeSnapshot(6000);

    const loadMonitor = useCallback(async () => {
        try {
            const data = await apiRequest<SystemMonitorPayload>('/api/admin/monitor');
            setMonitor(data);
        } catch {
            setMonitor(null);
        }
    }, []);

    useEffect(() => {
        void loadMonitor();
    }, [loadMonitor]);

    const handleDeleteFailed = async (id: number) => {
        await apiRequest(`/api/admin/monitor/failed/${id}`, { method: 'DELETE' });
        dispatch(pushToast({ message: `Failed job #${id} dihapus.`, tone: 'info' }));
        void loadMonitor();
    };

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] bg-white dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
                    <div className="flex items-center gap-6">
                        <Link to="/" className="inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1">
                            <img src={taohLogo} alt="TAOH" className="h-7 w-auto" />
                        </Link>
                        <nav className="flex items-center gap-4 text-sm">
                            <Link
                                to="/dashboard"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                Dashboard
                            </Link>
                            <Link
                                to="/settings/profile"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                Profil & Token
                            </Link>
                            <Link
                                to="/admin/rbac"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                RBAC
                            </Link>
                            <Link to="/admin/monitor" className="font-medium text-[#DC2626]">
                                Monitor
                            </Link>
                        </nav>
                    </div>
                    <span className="inline-flex items-center gap-1.5 font-mono text-xs text-[#706f6c]">
                        <span className={`h-2 w-2 rounded-full ${connected ? 'bg-emerald-500' : 'bg-zinc-400'}`} />
                        {snapshot?.channel ?? 'offline'}
                    </span>
                </div>
            </header>

            <main className="mx-auto max-w-5xl space-y-6 px-6 py-10">
                <div>
                    <h1 className="text-2xl font-semibold">System, Queue & Uploads Monitor</h1>
                    <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        Telemetri real-time database, antrean background job, plugin aktif, dan unggahan file.
                    </p>
                </div>

                <div className="grid gap-4 sm:grid-cols-4">
                    <div className="rounded-lg border border-[#e3e3e0] bg-white p-4 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <div className="text-xs text-[#706f6c]">Database</div>
                        <div className="mt-1 text-lg font-semibold">
                            {monitor ? (monitor.databaseOk ? 'Healthy' : 'Error') : '—'}
                        </div>
                    </div>
                    <div className="rounded-lg border border-[#e3e3e0] bg-white p-4 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <div className="text-xs text-[#706f6c]">Pending Jobs</div>
                        <div className="mt-1 text-lg font-semibold">
                            {snapshot?.pendingJobs ?? monitor?.pendingJobs ?? 0}
                        </div>
                    </div>
                    <div className="rounded-lg border border-[#e3e3e0] bg-white p-4 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <div className="text-xs text-[#706f6c]">Failed Jobs</div>
                        <div className="mt-1 text-lg font-semibold text-[#DC2626]">
                            {snapshot?.failedJobs ?? monitor?.failedJobs ?? 0}
                        </div>
                    </div>
                    <div className="rounded-lg border border-[#e3e3e0] bg-white p-4 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <div className="text-xs text-[#706f6c]">Active Plugins</div>
                        <div className="mt-1 text-lg font-semibold">
                            {snapshot?.pluginCount ?? monitor?.plugins.length ?? 0}
                        </div>
                    </div>
                </div>

                <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                    <h2 className="mb-3 text-sm font-semibold">File Uploads</h2>
                    <FileUpload />
                </section>

                <Can permission="roles.view">
                    <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-3 text-sm font-semibold">Failed Jobs</h2>
                        <DataTable
                            rows={monitor?.recentFailedJobs ?? []}
                            getRowKey={(row) => row.id}
                            emptyText="Tidak ada failed job."
                            columns={[
                                { key: 'id', header: 'ID', render: (r) => `#${r.id}` },
                                { key: 'queue', header: 'Queue', render: (r) => r.queue },
                                { key: 'failedAt', header: 'Failed At', render: (r) => r.failedAt },
                                {
                                    key: 'action',
                                    header: 'Aksi',
                                    render: (r) => (
                                        <button
                                            type="button"
                                            onClick={() => void handleDeleteFailed(r.id)}
                                            className="cursor-pointer text-red-600 hover:underline"
                                        >
                                            Hapus
                                        </button>
                                    ),
                                },
                            ]}
                        />
                    </section>
                </Can>
            </main>
        </div>
    );
}
