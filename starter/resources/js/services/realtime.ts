import { useCallback, useEffect, useState } from 'react';

import { apiRequest } from '@/services/api';

export interface RealtimeSnapshot {
    userId: number;
    channel: string;
    serverTime: string;
    pendingJobs: number;
    failedJobs: number;
    pluginCount: number;
}

/**
 * Polls `/api/realtime/snapshot` while the tab is visible and exposes live server state
 * for user channels (`private-users.{id}`) and queue telemetry.
 */
export function useRealtimeSnapshot(intervalMs = 5000) {
    const [snapshot, setSnapshot] = useState<RealtimeSnapshot | null>(null);
    const [connected, setConnected] = useState(false);

    const refresh = useCallback(async () => {
        try {
            const data = await apiRequest<RealtimeSnapshot>('/api/realtime/snapshot');
            setSnapshot(data);
            setConnected(true);
        } catch {
            setConnected(false);
        }
    }, []);

    useEffect(() => {
        void refresh();
        const timer = window.setInterval(() => {
            if (document.visibilityState === 'visible') {
                void refresh();
            }
        }, intervalMs);
        return () => window.clearInterval(timer);
    }, [intervalMs, refresh]);

    return { snapshot, connected, refresh };
}
