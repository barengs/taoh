import { useCallback, useEffect, useRef, useState } from 'react';

import { apiRequest } from '@/services/api';

export interface RealtimeSnapshot {
    userId: number;
    channel: string;
    serverTime: string;
    pendingJobs: number;
    failedJobs: number;
    pluginCount: number;
}

export interface RealtimeEnvelope<T = unknown> {
    event: string;
    payload: T;
    sentAt: string;
}

type EventCallback = (payload: unknown) => void;
type StatusCallback = (connected: boolean) => void;

class SharedRealtimeClient {
    private source: EventSource | null = null;
    private connected = false;
    private subscribers = 0;
    private readonly eventListeners = new Map<string, Set<EventCallback>>();
    private readonly statusListeners = new Set<StatusCallback>();
    private readonly boundEvents = new Set<string>();

    public retain(): () => void {
        this.subscribers += 1;
        this.ensureConnected();
        return () => {
            this.subscribers = Math.max(0, this.subscribers - 1);
            if (this.subscribers === 0) {
                this.close();
            }
        };
    }

    public onStatus(cb: StatusCallback): () => void {
        this.statusListeners.add(cb);
        cb(this.connected);
        return () => {
            this.statusListeners.delete(cb);
        };
    }

    public onEvent(eventName: string, cb: EventCallback): () => void {
        let bucket = this.eventListeners.get(eventName);
        if (!bucket) {
            bucket = new Set();
            this.eventListeners.set(eventName, bucket);
        }
        bucket.add(cb);
        this.bindEventSourceListener(eventName);

        return () => {
            bucket?.delete(cb);
        };
    }

    private setConnected(next: boolean): void {
        if (this.connected === next) {
            return;
        }
        this.connected = next;
        for (const cb of this.statusListeners) {
            cb(next);
        }
    }

    private ensureConnected(): void {
        if (this.source || typeof window === 'undefined' || typeof EventSource === 'undefined') {
            return;
        }

        const es = new EventSource('/api/realtime/stream', { withCredentials: true });
        this.source = es;

        es.addEventListener('connected', () => {
            this.setConnected(true);
        });
        es.onopen = () => {
            this.setConnected(true);
        };
        es.onerror = () => {
            this.setConnected(false);
        };

        for (const eventName of this.eventListeners.keys()) {
            this.bindEventSourceListener(eventName);
        }
    }

    private bindEventSourceListener(eventName: string): void {
        if (!this.source || this.boundEvents.has(eventName)) {
            return;
        }
        this.boundEvents.add(eventName);
        this.source.addEventListener(eventName, (raw) => {
            const msg = raw as MessageEvent<string>;
            let parsed: unknown = msg.data;
            try {
                const json = JSON.parse(msg.data) as RealtimeEnvelope;
                parsed = json && typeof json === 'object' && 'payload' in json ? json.payload : json;
            } catch {
                // plain text payload
            }
            const bucket = this.eventListeners.get(eventName);
            if (bucket) {
                for (const cb of bucket) {
                    cb(parsed);
                }
            }
        });
    }

    private close(): void {
        if (this.source) {
            this.source.close();
            this.source = null;
        }
        this.boundEvents.clear();
        this.setConnected(false);
    }
}

const sharedClient = new SharedRealtimeClient();

/**
 * Subscribes to a named real-time SSE event pushed by `/api/realtime/stream`.
 * Multiple components automatically share a single `EventSource` connection.
 */
export function useRealtimeEvent<T = unknown>(
    eventName: string,
    handler: (payload: T) => void,
): { connected: boolean } {
    const [connected, setConnected] = useState(false);
    const handlerRef = useRef(handler);
    handlerRef.current = handler;

    useEffect(() => {
        const release = sharedClient.retain();
        const offStatus = sharedClient.onStatus(setConnected);
        const offEvent = sharedClient.onEvent(eventName, (payload) => {
            handlerRef.current(payload as T);
        });
        return () => {
            offEvent();
            offStatus();
            release();
        };
    }, [eventName]);

    return { connected };
}

/**
 * Exposes live SSE connection status plus periodic fallback telemetry snapshot
 * from `/api/realtime/snapshot`.
 */
export function useRealtimeSnapshot(intervalMs = 10000) {
    const [snapshot, setSnapshot] = useState<RealtimeSnapshot | null>(null);
    const [snapshotOk, setSnapshotOk] = useState(false);
    const [sseConnected, setSseConnected] = useState(false);

    const refresh = useCallback(async () => {
        try {
            const data = await apiRequest<RealtimeSnapshot>('/api/realtime/snapshot');
            setSnapshot(data);
            setSnapshotOk(true);
        } catch {
            setSnapshotOk(false);
        }
    }, []);

    useEffect(() => {
        const release = sharedClient.retain();
        const offStatus = sharedClient.onStatus(setSseConnected);
        const offNotification = sharedClient.onEvent('notification.created', () => {
            void refresh();
        });
        const offPing = sharedClient.onEvent('realtime.ping', () => {
            void refresh();
        });

        void refresh();
        const timer = window.setInterval(() => {
            if (document.visibilityState === 'visible') {
                void refresh();
            }
        }, intervalMs);

        return () => {
            window.clearInterval(timer);
            offPing();
            offNotification();
            offStatus();
            release();
        };
    }, [intervalMs, refresh]);

    return { snapshot, connected: sseConnected || snapshotOk, sseConnected, refresh };
}
